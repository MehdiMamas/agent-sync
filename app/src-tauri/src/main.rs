#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)
)]
//! agent-sync desktop shell (v2-Plan step 7): tray, one window, one instance. Every command
//! word is answered by `agent-sync-cli` before Tauri starts; the app itself only draws what the
//! actor (`agent-sync-actions`) publishes and sends it the commands it is given.
mod capture;
#[cfg(target_os = "macos")]
mod mac_notify;
mod tray;
mod update;
mod window;

/// The window route a clicked notification opens.
const ROUTE: &str = "notifications";

use agent_sync_actions::{Command, Event, Handle, Secrets, Snapshot};
use agent_sync_cli::daemon::{single_instance, Instance};
use agent_sync_cli::Ctx;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const BACKGROUND: &str = "--background";
const REFRESH: &str = "--refresh";

fn ctx() -> Ctx {
    Ctx {
        name: "agent-sync",
        remove_jobs: true,
        refresh: std::env::current_exe().ok(),
        // the app's sign-in is in the keychain, for the window and for `agent-sync status` alike
        secrets: Some(Secrets(Arc::new(agent_sync_github::secrets::Keychain))),
        ..Ctx::cli()
    }
}

/// The bundle identifier is the single-instance key (a socket, mutex or D-Bus name): one per
/// state folder, so a dev build with its own `AGENT_SYNC_HOME` runs beside the installed app.
fn context() -> tauri::Context {
    let mut c = tauri::generate_context!();
    if let Some(home) = std::env::home_dir() {
        let state = agent_sync_fs::Home::from_env(&home).state;
        c.config_mut().identifier = agent_sync_cli::daemon::instance_id(
            &c.config().identifier,
            &agent_sync_fs::disk::default_state(&home),
            &state,
        );
    }
    c
}

/// The app starts only for no words, `--background` (autostart) and `--refresh`; any other word
/// is a command (`status`, `run-job`, `remove-jobs`, ...) and goes to the CLI.
fn is_app_launch(args: &[String]) -> bool {
    args.iter()
        .all(|a| a == BACKGROUND || a == REFRESH || a.starts_with("-psn_"))
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// The window's one way in: run a command, get its event. Everything else it learns from the
/// `snapshot` event.
#[tauri::command]
async fn send(app: AppHandle, h: State<'_, Handle>, cmd: Command) -> Result<Event, String> {
    // the updater plugin is the shell's, so "Check now" runs here
    if matches!(cmd, Command::CheckUpdate) {
        return update::answer(&app, &h).await;
    }
    h.send(cmd).await.map_err(|e| e.0)
}

/// "Restart to update": installs the verified download and restarts.
#[tauri::command]
fn install_update(app: AppHandle) -> Result<(), String> {
    update::restart_to_update(&app)
}

#[tauri::command]
fn snapshot(h: State<'_, Handle>) -> Snapshot {
    h.snapshot()
}

/// The two system pages the notification help opens (Parity 48); no other scheme is opened.
const SETTINGS_URIS: [&str; 2] = [
    "x-apple.systempreferences:com.apple.Notifications-Settings.extension",
    "ms-settings:notifications",
];

fn opens_as_url(t: &str) -> bool {
    t.starts_with("https://") || t.starts_with("http://") || SETTINGS_URIS.contains(&t)
}

/// Open a web address, a notification settings page or a file in the system handler (Parity 59).
/// Only `http(s)` addresses, exactly those two settings URIs and paths that exist.
/// `app/ui/src/fake.ts` `openTarget` applies the same list.
#[tauri::command]
fn open_target(app: AppHandle, target: String) -> Result<(), String> {
    let o = app.opener();
    if opens_as_url(&target) {
        o.open_url(target, None::<&str>).map_err(|e| e.to_string())
    } else if std::path::Path::new(&target).exists() {
        o.open_path(target, None::<&str>).map_err(|e| e.to_string())
    } else {
        Err("that file does not exist".into())
    }
}

/// macOS goes through `UNUserNotificationCenter`: the plugin's macOS path never asks for
/// permission, so nothing would show (v1 found this); other systems use the plugin.
fn desktop(app: &AppHandle, title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    if mac_notify::show(title, body).is_ok() {
        return;
    }
    if let Err(e) = app.notification().builder().title(title).body(body).show() {
        tracing::warn!("notification failed: {e}");
    }
}

/// Whether the system lets the app show notifications: `granted`, `denied`, `not_asked` or
/// `unknown` (not macOS, or not running from an app bundle). The window shows help on `denied`.
#[tauri::command]
async fn notification_permission() -> &'static str {
    #[cfg(target_os = "macos")]
    return tauri::async_runtime::spawn_blocking(mac_notify::permission)
        .await
        .unwrap_or("unknown");
    #[cfg(not(target_os = "macos"))]
    "unknown"
}

/// Clicking a notification opens the window on the Notifications screen (macOS: the delegate in
/// `mac_notify`; Windows: the plugin reports the click while the toast is on screen).
fn on_click(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    mac_notify::init(app);
    let a = app.clone();
    let registered = app.notification().on_action(move |action| {
        if action.action_id() == "tap" {
            let b = a.clone();
            let _ = a.run_on_main_thread(move || window::open(&b, Some(ROUTE)));
        }
    });
    if let Err(e) = registered {
        tracing::warn!("notification clicks are not handled: {e}");
    }
}

/// Tell the window and the tray on every change, and show new notifications on the desktop.
fn pump(app: AppHandle, h: Handle) {
    tauri::async_runtime::spawn(async move {
        let mut rx = h.watch();
        let mut sent: Option<Snapshot> = None;
        let mut seen = h.snapshot().notifications.iter().map(|n| n.id).max();
        let mut clock = tokio::time::interval(Duration::from_secs(30));
        loop {
            let s = rx.borrow_and_update().clone();
            tray::apply(&app, &s, now());
            if sent.as_ref() != Some(&s) {
                let _ = app.emit("snapshot", &s);
                for n in s.notifications.iter().filter(|n| Some(n.id) > seen) {
                    if !n.read && s.desktop_notifications {
                        desktop(&app, "Agent Sync", &n.text);
                    }
                }
                seen = seen.max(s.notifications.iter().map(|n| n.id).max());
                sent = Some(s);
            }
            tokio::select! {
                r = rx.changed() => if r.is_err() { break },
                _ = clock.tick() => {}
            }
        }
    });
}

/// First run: start at login, except in debug builds or with `AGENT_SYNC_NO_AUTOSTART`
/// (Parity 72). The choice is saved, so it is made once.
fn first_run_autostart(app: &AppHandle, h: &Handle) {
    if h.snapshot().start_at_login.is_some()
        || cfg!(debug_assertions)
        || agent_sync_fs::compat::env_var("AGENT_SYNC_NO_AUTOSTART", "CLAUDE_SYNC_NO_AUTOSTART")
            .is_some()
    {
        return;
    }
    let on = app.autolaunch().enable().is_ok();
    let h = h.clone();
    tauri::async_runtime::spawn(async move {
        let _ = h.send(Command::StartAtLogin { on }).await;
    });
}

/// Start at login, under the name `migrate_login_item` and the Windows uninstaller use.
fn login_item<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_autostart::Builder::new()
        .app_name(agent_sync_fs::tasks::LOGIN_ITEM)
        .args([BACKGROUND])
        .build()
}

/// v2.2.7 registered start-at-login as `claude-sync`. When it is on, register the new name
/// first, with this program's path as it is now, and only then remove the old one, so the login
/// item is never lost. Runs at every start and changes nothing once the old entry is gone.
/// After the bundle was renamed the new entry is written again so it never points at the old path.
fn migrate_login_item(h: &Handle) {
    if h.snapshot().start_at_login != Some(true) || cfg!(debug_assertions) {
        return;
    }
    let Some(exe) = std::env::var_os(RENAMED_EXE)
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
    else {
        return;
    };
    let item = |name: &str| {
        let mut b = auto_launch::AutoLaunchBuilder::new();
        b.set_app_name(name)
            .set_app_path(&exe.to_string_lossy())
            .set_args(&[BACKGROUND]);
        #[cfg(target_os = "macos")]
        b.set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent);
        b.build()
    };
    let (Ok(old), Ok(new)) = (item("claude-sync"), item(agent_sync_fs::tasks::LOGIN_ITEM)) else {
        return;
    };
    let had_old = old.is_enabled().unwrap_or(false);
    if (had_old || std::env::var_os(BUNDLE_RENAMED).is_some()) && new.enable().is_ok() && had_old {
        match old.disable() {
            Ok(()) => tracing::info!("migrated: start at login now runs as Agent Sync"),
            Err(e) => tracing::warn!("cannot remove the old login item: {e}"),
        }
    }
}

/// A start that cannot go on has no window to say so: write the reason to a file in the home
/// folder and show it in the system's own dialog (best effort; unverified on Windows and Linux).
fn tell_user(msg: &str) {
    eprintln!("agent-sync: {msg}");
    let text = format!("Agent Sync cannot start.\n\n{msg}\n");
    if let Some(h) = std::env::home_dir() {
        let _ = std::fs::write(h.join("agent-sync-start-error.txt"), &text);
    }
    let plain = text.replace(['"', '\'', '\\'], "");
    let _ = if cfg!(target_os = "macos") {
        agent_sync_fs::command("osascript")
            .args([
                "-e",
                &format!(
                    "display dialog \"{}\" buttons {{\"OK\"}} giving up after 30",
                    plain.replace('\n', " ")
                ),
            ])
            .status()
    } else if cfg!(windows) {
        agent_sync_fs::command("powershell")
            .args(["-NoProfile", "-Command", &format!("Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show('{}')", plain.replace('\n', " "))])
            .status()
    } else {
        agent_sync_fs::command("zenity")
            .args(["--error", "--no-markup", "--text", &plain])
            .status()
    };
}

/// Set for the program started again from the renamed bundle.
const BUNDLE_RENAMED: &str = "AGENT_SYNC_BUNDLE_RENAMED";
/// Where the program is after a rename whose restart failed (this process's own path is gone).
const RENAMED_EXE: &str = "AGENT_SYNC_RENAMED_EXE";

/// macOS: the updater fills the bundle it runs from, so after v2.2.7 updates itself the app is
/// still `claude-sync.app`. Rename it to `Agent Sync.app` (when that name is free and the folder
/// allows it) and start again from there; a rename that cannot happen leaves everything as it is
/// and is tried at the next start.
#[cfg(target_os = "macos")]
fn rename_bundle() {
    use std::os::unix::process::CommandExt;
    if cfg!(debug_assertions) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some((old, new)) = agent_sync_fs::compat::bundle_rename(&exe, |p| p.exists()) else {
        return;
    };
    if std::fs::rename(&old, &new).is_err() {
        return;
    }
    let again = agent_sync_fs::compat::in_bundle(&exe, &old, &new);
    let err = agent_sync_fs::command(&again)
        .args(std::env::args_os().skip(1))
        .env(BUNDLE_RENAMED, "1")
        .exec();
    // Not started again: this process still runs from the old, vanished path. Go on from the
    // renamed one so the login item is never written with the old path.
    eprintln!("agent-sync: renamed the app, but cannot start it again: {err}");
    std::env::set_var(BUNDLE_RENAMED, "1");
    std::env::set_var(RENAMED_EXE, &again);
}

#[cfg(not(target_os = "macos"))]
fn rename_bundle() {}

/// Debug builds only: `AGENT_SYNC_DEV_TOKEN` signs in with that token so the app can be tried
/// without an OAuth App; a token GitHub refuses is logged and ignored (as v1). The sign-in is
/// kept in memory (`agent_sync_cli::token::dev_token` makes the core's store a memory one), never
/// in the keychain.
#[cfg(debug_assertions)]
fn dev_token_sign_in(h: &Handle) {
    let Some(t) = agent_sync_fs::compat::env_var("AGENT_SYNC_DEV_TOKEN", "CLAUDE_SYNC_DEV_TOKEN")
        .map(|t| t.to_string_lossy().trim().to_string())
        .filter(|t| !t.is_empty() && h.snapshot().login.is_none())
    else {
        return;
    };
    let h = h.clone();
    tauri::async_runtime::spawn(async move {
        let tokens = agent_sync_github::Tokens::plain(&t);
        match h
            .send(Command::SignInDone(agent_sync_actions::Outcome::Tokens(
                tokens,
            )))
            .await
        {
            Ok(_) => tracing::info!("signed in with AGENT_SYNC_DEV_TOKEN"),
            Err(e) => tracing::warn!("AGENT_SYNC_DEV_TOKEN was not accepted: {}", e.0),
        }
    });
}

/// macOS and Linux release builds: `~/.local/bin/agent-sync` points at this binary, only when
/// that folder exists and the name is free (Parity 65).
#[cfg(unix)]
fn link_cli() {
    if cfg!(debug_assertions) {
        return;
    }
    let (Some(home), Ok(exe)) = (std::env::home_dir(), std::env::current_exe()) else {
        return;
    };
    let dir = home.join(".local/bin");
    // v2.2.7 linked `claude-sync`; that link goes (only a link to a program of that name).
    let old = dir.join("claude-sync");
    if std::fs::read_link(&old).is_ok_and(|t| t.file_name().is_some_and(|n| n == "claude-sync")) {
        let _ = std::fs::remove_file(&old);
    }
    let link = dir.join("agent-sync");
    if dir.is_dir() && std::fs::symlink_metadata(&link).is_err() {
        let _ = std::os::unix::fs::symlink(exe, link);
    }
}

#[cfg(not(unix))]
fn link_cli() {}

/// Held for the life of the app: `daemon.lock` and `daemon.owner` say who syncs on this machine.
#[derive(Default)]
struct Owner(Mutex<Option<Instance>>);

fn start(app: &AppHandle, background: bool) -> Result<(), String> {
    let ctx = ctx();
    let home = std::env::home_dir().ok_or("cannot find the home directory")?;
    let state = agent_sync_fs::Home::from_env(&home).state;
    let mut env = agent_sync_cli::env(&ctx)?;
    env.gh = Some(std::sync::Arc::new(agent_sync_cli::token::gh_token));
    let h = tauri::async_runtime::block_on(agent_sync_actions::spawn(env, Duration::from_secs(1)))
        .map_err(|e| e.0)?;
    // The hand-over from a v1 daemon ran when the core opened; a live v2 daemon that holds the
    // lock keeps it and the app goes on without (sync.lock keeps passes apart).
    match single_instance(&state, ctx.version) {
        Ok(Some(i)) => {
            let owner = app.state::<Owner>();
            let mut o = owner.0.lock().map_err(|e| e.to_string())?;
            *o = Some(i);
        }
        Ok(None) => tracing::info!("another daemon holds daemon.lock"),
        Err(e) => tracing::warn!("{e}"),
    }
    app.manage(h.clone());
    first_run_autostart(app, &h);
    migrate_login_item(&h);
    #[cfg(debug_assertions)]
    dev_token_sign_in(&h);
    link_cli();
    let s = h.snapshot();
    tray::build(app, &s, now()).map_err(|e| e.to_string())?;
    on_click(app);
    update::spawn(app.clone(), h.clone());
    pump(app.clone(), h);
    if !background || s.login.is_none() {
        window::open(app, None);
    } else {
        window::closed(app);
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !is_app_launch(&args[1..]) {
        std::process::exit(agent_sync_cli::run_status(args, &ctx()) as i32);
    }
    rename_bundle();
    let background = args.iter().any(|a| a == BACKGROUND);
    // before anything opens the state folder: the rename from claude-sync moves it
    // The v2.2.7 updater restarts the app while the old process may still hold the old folder
    // for a moment: wait for it to go (at most 10 s) before the move is refused.
    if let Some(h) = std::env::home_dir() {
        let old = agent_sync_fs::compat::old_state(&h);
        for _ in 0..20 {
            if agent_sync_cli::daemon::live_owner(&old).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    let moved = match agent_sync_cli::migrate_files(None) {
        Ok(m) => m,
        Err(e) => {
            tell_user(&e);
            std::process::exit(1);
        }
    };
    if let Some(h) = std::env::home_dir() {
        let _ = std::fs::remove_file(h.join("agent-sync-start-error.txt"));
    }
    let log = std::env::home_dir()
        .and_then(|h| agent_sync_fs::logging::init(&agent_sync_fs::Home::from_env(&h).state));
    for line in &moved {
        tracing::info!("migrated: {line}");
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // `--refresh`: another program changed the state; reload the screens, open nothing.
            if args.iter().any(|a| a == REFRESH) {
                if let Some(h) = app.try_state::<Handle>() {
                    let h = h.inner().clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = h.send(Command::Refresh).await;
                    });
                }
            } else {
                window::open(app, None);
            }
        }))
        .plugin(login_item())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Owner::default())
        .manage(update::Pending::default())
        .manage(tray::Shown::default())
        .invoke_handler(tauri::generate_handler![
            send,
            snapshot,
            install_update,
            open_target,
            notification_permission,
            capture::capture_screen
        ])
        .setup(move |app| start(app.handle(), background).map_err(Into::into))
        .build(context());
    let app = match app {
        Ok(a) => a,
        Err(e) => {
            eprintln!("agent-sync: {e}");
            std::process::exit(1);
        }
    };
    let mut log = log;
    app.run(move |app, event| match event {
        // Closing the window never quits: the app lives in the tray. Quit calls exit(0).
        RunEvent::ExitRequested {
            api, code: None, ..
        } => api.prevent_exit(),
        RunEvent::WindowEvent {
            label,
            event: tauri::WindowEvent::Destroyed,
            ..
        } if label == window::LABEL => window::closed(app),
        RunEvent::Exit => {
            // the log is flushed when the guard goes
            drop(log.take());
            // removes daemon.owner
            let owner = app.state::<Owner>();
            let taken = owner.0.lock().map(|mut o| o.take());
            drop(taken);
        }
        // Dock icon clicked (macOS) while no window shows.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => window::open(app, None),
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_the_two_notification_settings_uris_open_besides_web_addresses() {
        for ok in [
            "https://github.com/a/b",
            "http://localhost:1",
            "ms-settings:notifications",
            "x-apple.systempreferences:com.apple.Notifications-Settings.extension",
        ] {
            assert!(opens_as_url(ok), "{ok}");
        }
        for bad in [
            "ms-settings:",
            "ms-settings:privacy",
            "ms-settings:notifications ",
            "x-apple.systempreferences:",
            "x-apple.systempreferences:com.apple.preference.security",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "/tmp/x",
        ] {
            assert!(!opens_as_url(bad), "{bad}");
        }
    }

    #[test]
    fn only_no_words_and_the_two_flags_start_the_app() {
        assert!(is_app_launch(&v(&[])));
        assert!(is_app_launch(&v(&["--background"])));
        assert!(is_app_launch(&v(&["--refresh"])));
        assert!(!is_app_launch(&v(&["status"])));
        assert!(!is_app_launch(&v(&["run-job", "acme/a", "x"])));
        assert!(!is_app_launch(&v(&["remove-jobs"])));
        assert!(!is_app_launch(&v(&["--json", "status"])));
    }
}
