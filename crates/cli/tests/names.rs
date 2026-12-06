//! `service::migrate_names` against fake `systemctl`, `crontab` and `loginctl` programs on PATH.
//! One test, because it sets process-wide environment variables.
#![cfg(unix)]

use agent_sync_cli::service::migrate_names;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn shim(dir: &Path, name: &str, body: &str) {
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn old_unit_and_cron_move_once_and_a_failure_is_only_a_warning() {
    let d = tempfile::tempdir().unwrap();
    let bin = d.path().join("bin");
    let cfg = d.path().join("cfg");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(cfg.join("systemd/user")).unwrap();
    let log = d.path().join("calls");
    let tab = d.path().join("tab");
    let fail = d.path().join("fail");
    shim(
        &bin,
        "systemctl",
        &format!(
            "echo \"$@\" >> {}\n[ -e {} ] && [ \"$2\" = enable ] && exit 1\nexit 0",
            log.display(),
            fail.display()
        ),
    );
    shim(&bin, "loginctl", "exit 0");
    shim(
        &bin,
        "crontab",
        &format!(
            "if [ \"$1\" = -l ]; then cat {t} 2>/dev/null; else cat > {t}; fi",
            t = tab.display()
        ),
    );
    std::env::set_var("PATH", format!("{}:/usr/bin:/bin", bin.display()));
    std::env::set_var("XDG_CONFIG_HOME", &cfg);
    let old = cfg.join("systemd/user/claude-sync.service");
    let new = cfg.join("systemd/user/agent-sync.service");
    let exe = Path::new("/x/agent-sync-cli");
    std::fs::write(&old, "old").unwrap();
    std::fs::write(
        &tab,
        "@reboot '/x/claude-sync-cli' daemon # claude-sync\n0 3 * * * b.sh\n",
    )
    .unwrap();

    // a failing systemctl: a warning, the old unit stays, cron still moves, nothing panics
    std::fs::write(&fail, "").unwrap();
    let lines = migrate_names(true, exe);
    assert!(lines.iter().any(|l| l.starts_with("warning:")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("crontab")), "{lines:?}");
    assert!(old.exists(), "the old unit stays until the new one runs");
    std::fs::remove_file(&fail).unwrap();

    // success: new unit written and started, old unit gone
    std::fs::write(&tab, "@reboot x # claude-sync\n").unwrap();
    let lines = migrate_names(true, exe);
    assert!(!old.exists() && new.exists(), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("moved")), "{lines:?}");
    let calls = std::fs::read_to_string(&log).unwrap();
    assert!(calls.contains("enable --now agent-sync.service"));
    assert!(calls.contains("disable --now claude-sync.service"));
    assert!(std::fs::read_to_string(&tab)
        .unwrap()
        .contains("# agent-sync"));

    // second run: nothing to do, nothing called
    let before = std::fs::read_to_string(&log).unwrap();
    assert!(migrate_names(true, exe).is_empty());
    assert_eq!(std::fs::read_to_string(&log).unwrap(), before);
}
