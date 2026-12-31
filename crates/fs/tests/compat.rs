//! The rename from claude-sync: old env names, and the first-run move.
use agent_sync_fs::compat::{bundle_rename, env_var, in_bundle, migrate};
use agent_sync_fs::Home;
use std::path::Path;

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

#[test]
fn the_old_env_name_is_read_while_the_new_one_is_unset() {
    std::env::remove_var("AS_TEST_NEW");
    std::env::remove_var("AS_TEST_OLD");
    assert_eq!(env_var("AS_TEST_NEW", "AS_TEST_OLD"), None);
    std::env::set_var("AS_TEST_OLD", "old");
    assert_eq!(env_var("AS_TEST_NEW", "AS_TEST_OLD").unwrap(), "old");
    std::env::set_var("AS_TEST_NEW", "new");
    assert_eq!(env_var("AS_TEST_NEW", "AS_TEST_OLD").unwrap(), "new");
    std::env::set_var("AS_TEST_NEW", "");
    assert_eq!(env_var("AS_TEST_NEW", "AS_TEST_OLD").unwrap(), "old");
}

#[test]
fn an_old_install_moves_to_the_new_names_with_its_data_and_a_second_run_changes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    // the script runner's own folder is there and must stay as it is
    write(&home.join(".agent-sync/tasks/x.json"), "runner");
    write(&home.join(".claude-sync/token"), "secret");
    write(&home.join(".claude-sync/claude-sync.db"), "db");
    write(&home.join(".claude-sync/claude-sync.db-wal"), "wal");
    write(&home.join(".claude-sync/groups/a__b/CLAUDE.md"), "rules");
    write(&home.join(".ssh/claude-sync.conf"), "Host peer\n");
    write(
        &home.join(".ssh/config"),
        "Include claude-sync.conf\nHost mine\n",
    );
    let h = Home::under(home);

    let first = migrate(&h).unwrap();
    assert!(!first.is_empty());
    let new = home.join(".agent-sync/app");
    assert_eq!(
        std::fs::read_to_string(new.join("token")).unwrap(),
        "secret"
    );
    assert_eq!(
        std::fs::read_to_string(new.join("agent-sync.db")).unwrap(),
        "db"
    );
    assert_eq!(
        std::fs::read_to_string(new.join("agent-sync.db-wal")).unwrap(),
        "wal"
    );
    assert_eq!(
        std::fs::read_to_string(new.join("groups/a__b/CLAUDE.md")).unwrap(),
        "rules"
    );
    assert!(!home.join(".claude-sync").exists());
    assert_eq!(
        std::fs::read_to_string(home.join(".agent-sync/tasks/x.json")).unwrap(),
        "runner"
    );
    assert!(!home.join(".ssh/claude-sync.conf").exists());
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/agent-sync.conf")).unwrap(),
        "Host peer\n"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/config")).unwrap(),
        "Include agent-sync.conf\nHost mine\n"
    );

    assert!(migrate(&h).unwrap().is_empty(), "the second run is a no-op");
    assert_eq!(
        std::fs::read_to_string(new.join("token")).unwrap(),
        "secret"
    );
}

#[test]
fn a_v0_clone_keeps_its_folder_and_only_its_app_subfolder_moves() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".claude-sync/.git/HEAD"), "ref");
    write(&home.join(".claude-sync/app/token"), "secret");
    migrate(&Home::under(home)).unwrap();
    assert_eq!(
        std::fs::read_to_string(home.join(".agent-sync/app/token")).unwrap(),
        "secret"
    );
    assert!(home.join(".claude-sync/.git/HEAD").exists());
}

#[test]
fn with_both_folders_the_new_one_is_used_and_the_old_one_is_left_alone() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".claude-sync/token"), "old");
    write(&home.join(".agent-sync/app/token"), "new");
    assert!(migrate(&Home::under(home)).unwrap().is_empty());
    assert_eq!(
        std::fs::read_to_string(home.join(".claude-sync/token")).unwrap(),
        "old"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".agent-sync/app/token")).unwrap(),
        "new"
    );
}

#[test]
fn a_chosen_state_folder_is_never_moved() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".claude-sync/token"), "old");
    let h = Home::with(home, None, Some(home.join("mine").into()));
    assert!(migrate(&h).unwrap().is_empty());
    assert!(home.join(".claude-sync/token").exists());
}

#[test]
fn a_chosen_state_folder_keeps_its_place_and_its_database_gets_the_new_name() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join("mine/claude-sync.db"), "db");
    write(&home.join("mine/claude-sync.db-wal"), "wal");
    let h = Home::with(home, None, Some(home.join("mine").into()));
    assert!(!migrate(&h).unwrap().is_empty());
    let read = |f: &str| std::fs::read_to_string(home.join("mine").join(f)).unwrap();
    assert_eq!(read("agent-sync.db"), "db");
    assert_eq!(read("agent-sync.db-wal"), "wal");
    assert!(!home.join("mine/claude-sync.db").exists());
    // a database that already has the new name is never replaced
    write(&home.join("mine/claude-sync.db"), "older");
    assert!(migrate(&h).unwrap().is_empty());
    assert_eq!(read("agent-sync.db"), "db");
}

#[test]
fn an_ssh_conf_next_to_a_new_one_stays_and_the_include_waits_for_the_new_file() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".ssh/claude-sync.conf"), "old\n");
    write(&home.join(".ssh/agent-sync.conf"), "new\n");
    migrate(&Home::under(home)).unwrap();
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/claude-sync.conf")).unwrap(),
        "old\n"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/agent-sync.conf")).unwrap(),
        "new\n"
    );
}

#[test]
fn an_updated_mac_bundle_still_called_claude_sync_app_gets_the_new_name() {
    let exe = Path::new("/Applications/claude-sync.app/Contents/MacOS/agent-sync");
    let (old, new) = bundle_rename(exe, |_| false).unwrap();
    assert_eq!(old, Path::new("/Applications/claude-sync.app"));
    assert_eq!(new, Path::new("/Applications/Agent Sync.app"));
    assert_eq!(
        in_bundle(exe, &old, &new),
        Path::new("/Applications/Agent Sync.app/Contents/MacOS/agent-sync")
    );
    // already renamed, or the new name is taken, or not a bundle: nothing to do
    assert!(bundle_rename(exe, |p| p.ends_with("Agent Sync.app")).is_none());
    let ok = Path::new("/Applications/Agent Sync.app/Contents/MacOS/agent-sync");
    assert!(bundle_rename(ok, |_| false).is_none());
    assert!(bundle_rename(Path::new("/usr/local/bin/claude-sync"), |_| false).is_none());
}

#[test]
fn a_renamed_bundle_is_not_renamed_again() {
    let exe = Path::new("/Applications/claude-sync.app/Contents/MacOS/agent-sync");
    let (old, new) = bundle_rename(exe, |_| false).unwrap();
    let again = in_bundle(exe, &old, &new);
    // started again from the new path, nothing is left to rename, so the restart cannot loop
    assert!(bundle_rename(&again, |_| false).is_none());
    assert!(bundle_rename(&again, |_| true).is_none());
}
