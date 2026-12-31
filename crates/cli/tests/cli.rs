//! Exit codes (0 done, 1 failed, 2 wrong usage) and the `status --json` keys, on a temp home.
use agent_sync_cli::{command_names, run_status, Ctx};

fn go(home: &std::path::Path, args: &[&str]) -> u8 {
    let ctx = Ctx {
        home: Some(home.to_path_buf()),
        ..Ctx::cli()
    };
    let mut v = vec!["agent-sync-cli".to_string()];
    v.extend(args.iter().map(|s| s.to_string()));
    run_status(v, &ctx)
}

#[test]
fn exit_codes() {
    let h = tempfile::tempdir().unwrap();
    let p = h.path();
    for (args, code) in [
        (vec![], 2),
        (vec!["bogus"], 2),
        (vec!["join"], 2),
        (vec!["join", "nogroup"], 2),
        (vec!["ssh", "alias"], 2),
        (vec!["daemon", "--bogus"], 2),
        (vec!["remove-jobs"], 2),
        (vec!["version"], 0),
        (vec!["--version"], 0),
        (vec!["completions", "bash"], 0),
        (vec!["completions", "fish", "--json"], 0),
        (vec!["completions"], 2),
        (vec!["completions", "bogus"], 2),
        (vec!["status"], 0),
        (vec!["status", "--json"], 0),
        (vec!["ssh", "enable"], 0),
        (vec!["ssh", "status", "--json"], 0),
        (vec!["activity", "enable"], 0),
        (vec!["personal", "status"], 1),
        (vec!["groups"], 1),
        (vec!["sync"], 1),
        (vec!["join", "a/b"], 1),
        (vec!["review", "list"], 1),
        (vec!["personal", "enable"], 1),
        (vec!["run-job", "x"], 2),
        (vec!["run-job", "a/b", "x"], 1),
    ] {
        assert_eq!(go(p, &args), code, "{args:?}");
    }
    // `sync` is one of the commands that write the log file (v1 names, `agent-sync.<day>.log`).
    let logs: Vec<_> = std::fs::read_dir(p.join(".agent-sync/app/logs"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        logs.iter()
            .any(|n| n.starts_with("agent-sync.") && n.ends_with(".log")),
        "{logs:?}"
    );
}

#[test]
fn every_agents_md_command_is_in_the_tree() {
    let names = command_names();
    for c in [
        "login",
        "logout",
        "groups",
        "join",
        "leave",
        "sync",
        "status",
        "personal",
        "ssh",
        "activity",
        "packs",
        "review",
        "daemon",
        "service",
        "update",
        "version",
        "completions",
    ] {
        assert!(names.iter().any(|n| n == c), "{c}");
    }
    assert!(!names.iter().any(|n| n == "run-job" || n == "remove-jobs"));
}

#[test]
fn completions_have_every_visible_command_and_no_hidden_one() {
    use clap_complete::Shell;
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let script = agent_sync_cli::tree::completions(shell, "agent-sync");
        for c in command_names() {
            let word = |b: char| !(b.is_alphanumeric() || b == '-' || b == '_');
            assert!(script.split(word).any(|w| w == c), "{shell}: {c}");
        }
        for w in ["enable", "alias", "accept", "install"] {
            assert!(script.contains(w), "{shell}: {w}");
        }
        assert!(
            !script.contains("run-job") && !script.contains("remove-jobs"),
            "{shell}"
        );
        if shell == Shell::Bash {
            // each label that a command sets has its own list of words
            for label in script
                .split("cmd=\"")
                .skip(1)
                .map(|s| &s[..s.find('"').unwrap()])
            {
                assert!(
                    label.is_empty() || script.contains(&format!("\n        {label})\n")),
                    "{label}"
                );
            }
        }
        // the app answers as `agent-sync`, so its script is for that name
        assert!(!script.contains("agent-sync-cli"), "{shell}");
    }
}

#[test]
fn a_v1_daemon_that_holds_the_lock_makes_every_command_exit_1_and_nothing_is_imported() {
    let h = tempfile::tempdir().unwrap();
    let state = h.path().join(".agent-sync/app");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(state.join("app.json"), "{}").unwrap();
    let lock = std::fs::File::create(state.join("daemon.lock")).unwrap();
    lock.lock().unwrap();
    for args in [vec!["status"], vec!["status", "--json"], vec!["groups"]] {
        assert_eq!(go(h.path(), &args), 1, "{args:?}");
    }
    assert!(!state.join("daemon.owner").exists());
    drop(lock);
    // once it lets go, the next command imports
    assert_eq!(go(h.path(), &["status"]), 0);
}

#[test]
fn the_stuck_daemon_message_names_the_pid_and_the_stop_command() {
    let m = agent_sync_cli::v1_daemon_message(4242);
    assert!(
        m.contains("4242") && m.contains("did not stop in 30 s"),
        "{m}"
    );
    assert!(m.contains(if cfg!(windows) {
        "taskkill /PID 4242 /F"
    } else {
        "kill 4242"
    }));
}
