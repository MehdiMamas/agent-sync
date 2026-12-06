//! The rename from claude-sync (agent-sync-data#2083) as a person meets it: the first start after
//! the update, on a temp home.
use agent_sync_cli::{run_status, Ctx};
use agent_sync_github::secrets::{self, SecretStore, Tokens};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

fn go(home: &Path, args: &[&str]) -> u8 {
    let ctx = Ctx {
        home: Some(home.to_path_buf()),
        ..Ctx::cli()
    };
    let mut v = vec!["agent-sync-cli".to_string()];
    v.extend(args.iter().map(|s| s.to_string()));
    run_status(v, &ctx)
}

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

#[derive(Default)]
struct Mem(RefCell<HashMap<String, String>>);
impl SecretStore for Mem {
    fn get(&self, a: &str) -> agent_sync_github::Result<Option<String>> {
        Ok(self.0.borrow().get(a).cloned())
    }
    fn set(&self, a: &str, s: &str) -> agent_sync_github::Result<()> {
        self.0.borrow_mut().insert(a.into(), s.into());
        Ok(())
    }
    fn delete(&self, a: &str) -> agent_sync_github::Result<()> {
        self.0.borrow_mut().remove(a);
        Ok(())
    }
}

const TOKEN: &str = r#"{"login":"ann","tokens":{"access_token":"gho_x"}}"#;

#[test]
fn old_folder_keychain_item_and_ssh_file_arrive_under_the_new_names_signed_in_and_a_second_run_changes_nothing(
) {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".agent-sync/tasks/x.json"), "runner");
    write(&home.join(".claude-sync/token"), TOKEN);
    write(&home.join(".claude-sync/claude-sync.db"), "db");
    write(&home.join(".claude-sync/groups/a__b/CLAUDE.md"), "rules");
    write(&home.join(".ssh/claude-sync.conf"), "Host peer\n");
    write(&home.join(".ssh/config"), "Include claude-sync.conf\n");
    let (old, new) = (Mem::default(), Mem::default());
    secrets::save(&old, "ann", &Tokens::plain("gho_k")).unwrap();

    // the entry the CLI and the app both call moves the folder and the ssh file (the keychain
    // item moves in the same call on a real run; here a memory store stands in for it)
    let lines = agent_sync_cli::migrate_files(Some(home.to_path_buf())).unwrap();
    assert!(!lines.is_empty());
    assert!(secrets::migrate(&new, &old).unwrap());

    let state = home.join(".agent-sync/app");
    assert_eq!(std::fs::read_to_string(state.join("token")).unwrap(), TOKEN);
    assert!(state.join("agent-sync.db").exists() && !state.join("claude-sync.db").exists());
    let saved = secrets::file_load(&state.join("token")).unwrap().unwrap();
    assert_eq!(saved.login, "ann", "the CLI's file sign-in survives");
    assert_eq!(
        std::fs::read_to_string(state.join("groups/a__b/CLAUDE.md")).unwrap(),
        "rules"
    );
    assert!(!home.join(".claude-sync").exists());
    assert_eq!(
        std::fs::read_to_string(home.join(".agent-sync/tasks/x.json")).unwrap(),
        "runner"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/agent-sync.conf")).unwrap(),
        "Host peer\n"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".ssh/config")).unwrap(),
        "Include agent-sync.conf\n"
    );
    let (login, t) = secrets::load(&new).unwrap().unwrap();
    assert_eq!((login.as_str(), t.access_token.as_str()), ("ann", "gho_k"));
    assert!(secrets::load(&old).unwrap().is_none());

    // second run: nothing moves, nothing is lost
    let before = std::fs::read(state.join("token")).unwrap();
    assert_ne!(go(home, &["status"]), 2);
    assert!(!secrets::migrate(&new, &old).unwrap());
    assert_eq!(std::fs::read(state.join("token")).unwrap(), before);
    assert!(!home.join(".claude-sync").exists());
}

/// The reviewer's case: the move fails (here the home folder is read-only, so the old folder
/// cannot leave it). Nothing may create or fill the new folder meanwhile, or the next start would
/// see "both exist" and never move the data.
#[cfg(unix)]
#[test]
fn a_failed_move_creates_nothing_new_and_the_next_start_moves_the_data() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".claude-sync/note"), "data");
    std::fs::create_dir_all(home.join(".agent-sync")).unwrap();
    let set = |m| std::fs::set_permissions(home, std::fs::Permissions::from_mode(m)).unwrap();
    set(0o555);
    let code = go(home, &["status"]);
    let created = home.join(".agent-sync/app").exists();
    set(0o755);
    assert_eq!(code, 1, "a failed move stops the command");
    assert!(!created, "the new folder was created after a failed move");
    assert!(
        home.join(".claude-sync/note").exists(),
        "the old data stays"
    );

    assert_eq!(go(home, &["status"]), 0);
    assert_eq!(
        std::fs::read_to_string(home.join(".agent-sync/app/note")).unwrap(),
        "data"
    );
    assert!(!home.join(".claude-sync").exists());
}

/// A v2.2.4 daemon still runs from the old folder: nothing moves, nothing is created, the
/// error names the process, and the move happens once it is gone.
#[test]
fn a_live_daemon_in_the_old_folder_stops_the_move() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    write(&home.join(".claude-sync/note"), "data");
    let me = agent_sync_actions::handover::own_owner("2.2.4");
    write(
        &home.join(".claude-sync/daemon.owner"),
        &serde_json::to_string(&me).unwrap(),
    );
    let e = agent_sync_cli::migrate_files(Some(home.to_path_buf())).unwrap_err();
    assert!(
        e.contains(&me.pid.to_string()) && e.contains("nothing was changed"),
        "{e}"
    );
    assert!(!home.join(".agent-sync").exists());
    assert_eq!(go(home, &["status"]), 1);

    std::fs::remove_file(home.join(".claude-sync/daemon.owner")).unwrap();
    assert!(agent_sync_cli::migrate_files(Some(home.to_path_buf())).is_ok());
    assert!(home.join(".agent-sync/app/note").exists());
}
