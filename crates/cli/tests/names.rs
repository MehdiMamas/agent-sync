//! The move of the v2.2.4 systemd unit and crontab lines, against fake `systemctl`, `crontab`
//! and `loginctl` programs on PATH. One test function, because it sets process-wide variables.
#![cfg(unix)]

use agent_sync_cli::service::{migrate_at_start, move_unit};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

struct Fake {
    _d: tempfile::TempDir,
    log: PathBuf,
    fail: PathBuf,
    tab: PathBuf,
    writes: PathBuf,
    old: PathBuf,
    new: PathBuf,
    /// The daemon.owner the new unit's daemon would write; removed = it never shows up.
    owner_src: PathBuf,
    state: PathBuf,
    _child: std::process::Child,
}

const WAIT: Duration = Duration::from_millis(600);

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
    let child = agent_sync_fs::command("sleep").arg("60").spawn().unwrap();
    let owner = agent_sync_actions::handover::owner_of(child.id(), "2.3.0");
    let owner_src = p.join("owner.json");
    std::fs::write(&owner_src, serde_json::to_string(&owner).unwrap()).unwrap();
    let state = p.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let f = Fake {
        owner_src,
        state,
        _child: child,
        log: p.join("calls"),
        fail: p.join("fail"),
        tab: p.join("tab"),
        writes: p.join("writes"),
        old: cfg.join("systemd/user/claude-sync.service"),
        new: cfg.join("systemd/user/agent-sync-daemon.service"),
        _d: d,
    };
    // `fail` holds "<verb> <unit>" of the one call that exits 1
    shim(
        &bin,
        "systemctl",
        &format!(
            "echo \"$@\" >> {}\n[ \"$(cat {} 2>/dev/null)\" = \"$2 $3\" ] && exit 1\n[ \"$2 $3\" = \"start agent-sync-daemon.service\" ] && [ -e {} ] && cp {} {}/daemon.owner\nexit 0",
            f.log.display(),
            f.fail.display(),
            f.owner_src.display(),
            f.owner_src.display(),
            f.state.display()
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
    let (handed, lines) = migrate_at_start(true, true, Path::new(EXE), &f.state, WAIT);
    let l = log(&f);
    assert!(handed, "{lines:?} {l:?}");
    assert!(at(&l, "enable agent-sync-daemon.service") < at(&l, "start agent-sync-daemon.service"));
    assert!(at(&l, "start agent-sync-daemon.service") < at(&l, "disable claude-sync.service"));
    assert!(
        !l.iter()
            .any(|x| x.starts_with("stop") || x.contains("--now")),
        "{l:?}"
    );
    assert!(!f.old.exists() && f.new.exists());

    // the start fails: the old unit is untouched, the new one is gone again, the daemon goes on
    for verb in [
        "start agent-sync-daemon.service",
        "enable agent-sync-daemon.service",
    ] {
        let f = fake();
        std::fs::write(&f.fail, verb).unwrap();
        let (handed, lines) = migrate_at_start(true, true, Path::new(EXE), &f.state, WAIT);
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
                l.contains(&"disable agent-sync-daemon.service".to_string()),
                "{l:?}"
            );
        } else {
            assert!(!l.iter().any(|x| x.starts_with("start")), "{l:?}");
        }
    }

    // a daemon started by hand (not in the old unit) touches no unit
    let f = fake();
    let (handed, lines) = migrate_at_start(true, false, Path::new(EXE), &f.state, WAIT);
    assert!(!handed && lines.is_empty() && log(&f).is_empty());
    assert!(f.old.exists());

    // `service install` from a terminal, the new unit will not start: the old one is stopped to
    // free the lock, then started again, and its file stays
    let f = fake();
    std::fs::write(&f.fail, "start agent-sync-daemon.service").unwrap();
    assert!(move_unit(Path::new(EXE), false, &f.state, WAIT).is_err());
    let l = log(&f);
    assert!(at(&l, "stop claude-sync.service") < at(&l, "start agent-sync-daemon.service"));
    assert_eq!(l.last().unwrap(), "start claude-sync.service");
    assert!(f.old.exists() && !f.new.exists());

    // `start` works but no daemon ever writes daemon.owner: rolled back, the old unit kept; from
    // a terminal the old unit is started again
    for inside in [true, false] {
        let f = fake();
        std::fs::remove_file(&f.owner_src).unwrap();
        let r = if inside {
            migrate_at_start(true, true, Path::new(EXE), &f.state, WAIT).0
        } else {
            move_unit(Path::new(EXE), false, &f.state, WAIT).is_ok()
        };
        let l = log(&f);
        assert!(!r && f.old.exists() && !f.new.exists(), "{l:?}");
        assert!(
            !l.iter().any(|x| x == "disable claude-sync.service"),
            "{l:?}"
        );
        assert!(
            l.contains(&"stop agent-sync-daemon.service".to_string()),
            "{l:?}"
        );
        assert_eq!(
            l.last().unwrap() == "start claude-sync.service",
            !inside,
            "{l:?}"
        );
    }

    // `stop claude-sync` fails from a terminal: nothing moves, the new unit is removed again
    let f = fake();
    std::fs::write(&f.fail, "stop claude-sync.service").unwrap();
    assert!(move_unit(Path::new(EXE), false, &f.state, WAIT).is_err());
    let l = log(&f);
    assert!(
        !l.iter().any(|x| x == "start agent-sync-daemon.service"),
        "{l:?}"
    );
    assert!(f.old.exists() && !f.new.exists());

    // an agent-sync-daemon.service that was installed before is not disabled by a failed move
    let f = fake();
    std::fs::write(
        &f.new,
        format!("{}\nmine", agent_sync_cli::service::UNIT_MARK),
    )
    .unwrap();
    std::fs::write(&f.fail, "start agent-sync-daemon.service").unwrap();
    assert!(move_unit(Path::new(EXE), false, &f.state, WAIT).is_err());
    assert!(f.new.exists());
    assert!(!log(&f)
        .iter()
        .any(|x| x == "disable agent-sync-daemon.service"));

    // The script runner's own `agent-sync.service` (oneshot) and `agent-sync.timer` sit beside:
    // the daemon unit gets its own name and both files stay byte-identical and untouched.
    let f = fake();
    let dir = f.old.parent().unwrap().to_path_buf();
    let (rs, rt) = (dir.join("agent-sync.service"), dir.join("agent-sync.timer"));
    std::fs::write(&rs, "[Service]\nType=oneshot\nExecStart=/bin/bash run.sh\n").unwrap();
    std::fs::write(&rt, "[Timer]\nOnBootSec=1min\n").unwrap();
    let (before_s, before_t) = (std::fs::read(&rs).unwrap(), std::fs::read(&rt).unwrap());
    let (handed, _) = migrate_at_start(true, true, Path::new(EXE), &f.state, WAIT);
    let l = log(&f);
    assert!(handed && f.new.exists() && !f.old.exists(), "{l:?}");
    assert_eq!(std::fs::read(&rs).unwrap(), before_s);
    assert_eq!(std::fs::read(&rt).unwrap(), before_t);
    assert!(
        !l.iter()
            .any(|x| x.contains("agent-sync.service") || x.contains("agent-sync.timer")),
        "the runner's units were named in {l:?}"
    );
    assert!(
        l.contains(&"start agent-sync-daemon.service".to_string()),
        "{l:?}"
    );

    // a file at the daemon unit's own path that agent-sync did not write is refused and kept
    let f = fake();
    std::fs::write(&f.new, "[Service]\nType=oneshot\n").unwrap();
    let (handed, lines) = migrate_at_start(true, true, Path::new(EXE), &f.state, WAIT);
    assert!(
        !handed && lines.iter().any(|x| x.starts_with("warning:")),
        "{lines:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&f.new).unwrap(),
        "[Service]\nType=oneshot\n"
    );
    assert!(f.old.exists() && log(&f).is_empty());

    // cron: old lines replaced, others kept, a second run writes nothing
    let f = fake();
    std::fs::write(
        &f.tab,
        "@reboot '/x/claude-sync-cli' daemon # claude-sync\n0 3 * * * b.sh\n",
    )
    .unwrap();
    let (_, lines) = migrate_at_start(false, false, Path::new(EXE), &f.state, WAIT);
    assert!(lines.iter().any(|x| x.contains("crontab")));
    let t = std::fs::read_to_string(&f.tab).unwrap();
    assert!(
        t.contains("0 3 * * * b.sh") && t.contains("# agent-sync") && !t.contains("# claude-sync")
    );
    let before = std::fs::read_to_string(&f.writes).unwrap();
    let (_, lines) = migrate_at_start(false, false, Path::new(EXE), &f.state, WAIT);
    assert!(lines.is_empty());
    assert_eq!(std::fs::read_to_string(&f.writes).unwrap(), before);
}
