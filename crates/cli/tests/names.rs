//! The move of the v2.2.4 systemd unit and crontab lines, against fake `systemctl`, `crontab`
//! and `loginctl` programs on PATH. One test function, because it sets process-wide variables.
#![cfg(unix)]

use agent_sync_cli::service::{migrate_at_start, move_unit};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

struct Fake {
    _d: tempfile::TempDir,
    log: PathBuf,
    fail: PathBuf,
    tab: PathBuf,
    writes: PathBuf,
    old: PathBuf,
    new: PathBuf,
}

fn shim(dir: &Path, name: &str, body: &str) {
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn fake() -> Fake {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let (bin, cfg) = (p.join("bin"), p.join("cfg"));
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(cfg.join("systemd/user")).unwrap();
    let f = Fake {
        log: p.join("calls"),
        fail: p.join("fail"),
        tab: p.join("tab"),
        writes: p.join("writes"),
        old: cfg.join("systemd/user/claude-sync.service"),
        new: cfg.join("systemd/user/agent-sync.service"),
        _d: d,
    };
    // `fail` holds "<verb> <unit>" of the one call that exits 1
    shim(
        &bin,
        "systemctl",
        &format!(
            "echo \"$@\" >> {}\n[ \"$(cat {} 2>/dev/null)\" = \"$2 $3\" ] && exit 1\nexit 0",
            f.log.display(),
            f.fail.display()
        ),
    );
    shim(&bin, "loginctl", "exit 0");
    shim(
        &bin,
        "crontab",
        &format!(
            "if [ \"$1\" = -l ]; then cat {t} 2>/dev/null; else echo w >> {w}; cat > {t}; fi",
            t = f.tab.display(),
            w = f.writes.display()
        ),
    );
    std::env::set_var("PATH", format!("{}:/usr/bin:/bin", bin.display()));
    std::env::set_var("XDG_CONFIG_HOME", &cfg);
    std::fs::write(&f.old, "old").unwrap();
    f
}

fn log(f: &Fake) -> Vec<String> {
    std::fs::read_to_string(&f.log)
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim_start_matches("--user ").to_string())
        .collect()
}

fn at(l: &[String], what: &str) -> usize {
    l.iter()
        .position(|x| x == what)
        .unwrap_or_else(|| panic!("{what} not in {l:?}"))
}

const EXE: &str = "/x/agent-sync-cli";

#[test]
fn the_unit_and_cron_move_without_ever_leaving_the_machine_with_no_unit() {
    // handoff from inside the old unit: enable, start, then retire the old one; never stop it
    let f = fake();
    let (handed, lines) = migrate_at_start(true, true, Path::new(EXE));
    let l = log(&f);
    assert!(handed, "{lines:?} {l:?}");
    assert!(at(&l, "enable agent-sync.service") < at(&l, "start agent-sync.service"));
    assert!(at(&l, "start agent-sync.service") < at(&l, "disable claude-sync.service"));
    assert!(
        !l.iter()
            .any(|x| x.starts_with("stop") || x.contains("--now")),
        "{l:?}"
    );
    assert!(!f.old.exists() && f.new.exists());

    // the start fails: the old unit is untouched, the new one is gone again, the daemon goes on
    for verb in ["start agent-sync.service", "enable agent-sync.service"] {
        let f = fake();
        std::fs::write(&f.fail, verb).unwrap();
        let (handed, lines) = migrate_at_start(true, true, Path::new(EXE));
        let l = log(&f);
        assert!(
            !handed && lines.iter().any(|x| x.starts_with("warning:")),
            "{lines:?}"
        );
        assert!(f.old.exists() && !f.new.exists(), "{verb}");
        assert!(
            !l.iter().any(|x| x == "disable claude-sync.service"),
            "{l:?}"
        );
        if verb.starts_with("start") {
            assert!(
                l.contains(&"disable agent-sync.service".to_string()),
                "{l:?}"
            );
        } else {
            assert!(!l.iter().any(|x| x.starts_with("start")), "{l:?}");
        }
    }

    // a daemon started by hand (not in the old unit) touches no unit
    let f = fake();
    let (handed, lines) = migrate_at_start(true, false, Path::new(EXE));
    assert!(!handed && lines.is_empty() && log(&f).is_empty());
    assert!(f.old.exists());

    // `service install` from a terminal, the new unit will not start: the old one is stopped to
    // free the lock, then started again, and its file stays
    let f = fake();
    std::fs::write(&f.fail, "start agent-sync.service").unwrap();
    assert!(move_unit(Path::new(EXE), false).is_err());
    let l = log(&f);
    assert!(at(&l, "stop claude-sync.service") < at(&l, "start agent-sync.service"));
    assert_eq!(l.last().unwrap(), "start claude-sync.service");
    assert!(f.old.exists() && !f.new.exists());

    // cron: old lines replaced, others kept, a second run writes nothing
    let f = fake();
    std::fs::write(
        &f.tab,
        "@reboot '/x/claude-sync-cli' daemon # claude-sync\n0 3 * * * b.sh\n",
    )
    .unwrap();
    let (_, lines) = migrate_at_start(false, false, Path::new(EXE));
    assert!(lines.iter().any(|x| x.contains("crontab")));
    let t = std::fs::read_to_string(&f.tab).unwrap();
    assert!(
        t.contains("0 3 * * * b.sh") && t.contains("# agent-sync") && !t.contains("# claude-sync")
    );
    let before = std::fs::read_to_string(&f.writes).unwrap();
    let (_, lines) = migrate_at_start(false, false, Path::new(EXE));
    assert!(lines.is_empty());
    assert_eq!(std::fs::read_to_string(&f.writes).unwrap(), before);
}
