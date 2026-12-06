//! `service install|remove|status`: keep the daemon running without a desktop.
//!
//! With systemd running: a user unit `agent-sync.service` (started at boot when lingering
//! is on, restarted on failure). Without it (WSL without systemd, containers, minimal
//! hosts): crontab lines, `@reboot` plus a 5-minute check. A second `daemon` exits at once
//! (it cannot take `daemon.lock`), so the check never starts a duplicate.
use std::path::{Path, PathBuf};

pub const UNIT: &str = "agent-sync.service";
/// Ends every crontab line this program owns.
pub const CRON_MARK: &str = "# agent-sync";
/// What v2.2.4 installed: still recognised, so `install` replaces it and `remove` removes it.
pub const OLD_UNIT: &str = "claude-sync.service";
pub const OLD_CRON_MARK: &str = "# claude-sync";

fn ours(line: &str) -> bool {
    let l = line.trim_end();
    l.ends_with(CRON_MARK) || l.ends_with(OLD_CRON_MARK)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    Systemd,
    Cron,
}

/// systemd is the init system and answers (the directory exists only then).
pub fn systemd_running() -> bool {
    Path::new("/run/systemd/system").is_dir()
}

pub fn detect() -> Mode {
    if systemd_running() {
        Mode::Systemd
    } else {
        Mode::Cron
    }
}

/// A word safe in a unit's `ExecStart=`.
fn quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('%', "%%")
    )
}

pub fn unit_text(exe: &Path) -> String {
    format!(
        "[Unit]\nDescription=agent-sync background sync\nAfter=network-online.target\nWants=network-online.target\n\n[Service]\nExecStart={} daemon\nRestart=on-failure\nRestartSec=30\n\n[Install]\nWantedBy=default.target\n",
        quote(&exe.to_string_lossy())
    )
}

/// A word safe in a crontab line (`%` starts stdin there).
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''").replace('%', "\\%"))
}

pub fn cron_lines(exe: &Path) -> Vec<String> {
    let cmd = format!(
        "{} daemon >/dev/null 2>&1 {CRON_MARK}",
        sh_quote(&exe.to_string_lossy())
    );
    vec![format!("@reboot {cmd}"), format!("*/5 * * * * {cmd}")]
}

/// `existing` without our lines.
pub fn strip_cron(existing: &str) -> String {
    existing
        .lines()
        .filter(|l| !ours(l))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// `existing` with our lines in place of any older ones.
pub fn merge_cron(existing: &str, exe: &Path) -> String {
    let mut out = strip_cron(existing);
    for l in cron_lines(exe) {
        out.push_str(&l);
        out.push('\n');
    }
    out
}

fn unit_path(name: &str) -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|h| h.join(".config")))
        .ok_or("cannot find the home directory")?;
    Ok(base.join("systemd/user").join(name))
}

/// Which unit file is in `dir` (the user unit folder): ours, else the one v2.2.4 installed.
fn unit_in(dir: &Path) -> Option<&'static str> {
    [UNIT, OLD_UNIT].into_iter().find(|n| dir.join(n).exists())
}

fn installed_unit() -> Option<&'static str> {
    unit_in(unit_path(UNIT).ok()?.parent()?)
}

/// The command that restarts the daemon under the unit that is really installed.
pub fn restart_hint() -> String {
    format!(
        "systemctl --user restart {}",
        installed_unit().unwrap_or(UNIT)
    )
}

/// What ends a daemon that runs from the old state folder.
pub fn stop_hint() -> String {
    match installed_unit() {
        Some(u) => format!("systemctl --user stop {u}"),
        None => "end its process, for example `pkill -f 'sync-cli daemon'`".into(),
    }
}

/// True when `table` still holds lines marked by v2.2.4.
fn has_old_cron(table: &str) -> bool {
    table.lines().any(|l| l.trim_end().ends_with(OLD_CRON_MARK))
}

/// Move what v2.2.4 installed to the new names: the systemd unit (written fresh, the old one
/// stopped and removed, the new one started) and the crontab lines. Called by `update`, never
/// from the daemon, so it never pulls a unit from under the process that runs in it. Best
/// effort: a failure becomes a line starting with `warning:` and the next `update` or
/// `service install` tries again; nothing to move means nothing touched.
pub fn migrate_names(systemd: bool, exe: &Path) -> Vec<String> {
    let mut done = Vec::new();
    if cfg!(not(unix)) {
        return done;
    }
    if systemd && unit_path(OLD_UNIT).is_ok_and(|p| p.exists()) {
        match install_unit(exe) {
            Ok(_) => done.push(format!("moved {OLD_UNIT} to {UNIT} and started it")),
            Err(e) => done.push(format!("warning: cannot move {OLD_UNIT}: {e}")),
        }
    }
    if let Ok(table) = crontab_read() {
        if has_old_cron(&table) {
            match crontab_write(&merge_cron(&table, exe)) {
                Ok(()) => done.push("renamed the crontab lines".into()),
                Err(e) => done.push(format!("warning: cannot rename the crontab lines: {e}")),
            }
        }
    }
    done
}

/// Write the user unit, replace a v2.2.4 one, enable and start it.
fn install_unit(exe: &Path) -> Result<String, String> {
    // The old unit's daemon holds the lock, so it stops first; its file goes only after the new
    // unit runs, so a failure in between leaves the old file for the next try.
    let old = unit_path(OLD_UNIT)?;
    if old.exists() {
        let _ = run("systemctl", &["--user", "disable", "--now", OLD_UNIT]);
    }
    let path = unit_path(UNIT)?;
    std::fs::create_dir_all(path.parent().ok_or("bad unit path")?)
        .and_then(|_| std::fs::write(&path, unit_text(exe)))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    run("systemctl", &["--user", "daemon-reload"])?;
    run("systemctl", &["--user", "enable", "--now", UNIT])?;
    if old.exists() {
        std::fs::remove_file(&old).map_err(|e| format!("cannot remove {}: {e}", old.display()))?;
        let _ = run("systemctl", &["--user", "daemon-reload"]);
    }
    let mut msg = format!("Installed {} and started it.", path.display());
    // Without lingering a user service stops at logout and starts only at login.
    let user = std::env::var("USER").unwrap_or_default();
    if !user.is_empty() && run("loginctl", &["enable-linger", &user]).is_err() {
        msg.push_str("\nIt runs while you are logged in. To keep it running after logout and start it at boot, run once: sudo loginctl enable-linger $USER");
    }
    Ok(msg)
}

fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let out = agent_sync_fs::command(cmd)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run {cmd}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{cmd} {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// What `crontab -l` answered: its text, an empty table (the user has none yet), or an error.
/// Only "no crontab for <user>" is empty; any other failure must not become an empty table,
/// because the caller writes the table back and would wipe the user's other lines.
fn crontab_decide(success: bool, stdout: &str, stderr: &str) -> Result<String, String> {
    if success {
        Ok(stdout.to_string())
    } else if stderr.to_lowercase().contains("no crontab") {
        Ok(String::new())
    } else {
        Err(format!("crontab -l failed: {}", stderr.trim()))
    }
}

fn crontab_read() -> Result<String, String> {
    let out = agent_sync_fs::command("crontab")
        .arg("-l")
        .output()
        .map_err(|e| {
            format!(
                "cannot run crontab: {e} (install cron, or run `agent-sync-cli daemon` yourself)"
            )
        })?;
    crontab_decide(
        out.status.success(),
        &String::from_utf8_lossy(&out.stdout),
        &String::from_utf8_lossy(&out.stderr),
    )
}

fn crontab_write(text: &str) -> Result<(), String> {
    use std::io::Write;
    let mut child = agent_sync_fs::command("crontab")
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "cannot run crontab: {e} (install cron, or run `agent-sync-cli daemon` yourself)"
            )
        })?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(text.as_bytes())
        .map_err(|e| e.to_string())?;
    let status = child.wait().map_err(|e| e.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or("crontab refused the new table".into())
}

fn exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))
}

pub fn install() -> Result<String, String> {
    if cfg!(not(unix)) {
        return Err(
            "`service` is for Linux and macOS servers; on a desktop the app starts at login."
                .into(),
        );
    }
    let exe = exe()?;
    match detect() {
        Mode::Systemd => install_unit(&exe),
        Mode::Cron => {
            crontab_write(&merge_cron(&crontab_read()?, &exe))?;
            // Cron starts it within 5 minutes; start it now too.
            let started = agent_sync_fs::command(&exe)
                .arg("daemon")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok();
            Ok(format!(
                "systemd is not running here, so the crontab got two lines: at boot and every 5 minutes (a second daemon exits at once).{}",
                if started { "\nThe daemon is started." } else { "" }
            ))
        }
    }
}

/// Stop, disable and delete the user unit `name`; `Ok(Some(path))` when there was one.
fn remove_unit(name: &str) -> Result<Option<PathBuf>, String> {
    let path = unit_path(name)?;
    if !path.exists() {
        return Ok(None);
    }
    // Not running or not enabled is fine: we are removing it anyway.
    let _ = run("systemctl", &["--user", "disable", "--now", name]);
    std::fs::remove_file(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
    let _ = run("systemctl", &["--user", "daemon-reload"]);
    Ok(Some(path))
}

pub fn remove() -> Result<String, String> {
    let mut done = Vec::new();
    if systemd_running() {
        for name in [UNIT, OLD_UNIT] {
            if let Some(path) = remove_unit(name)? {
                done.push(format!("removed {}", path.display()));
            }
        }
    }
    // No crontab program (no cron here) means nothing of ours is in it; any other
    // failure aborts before anything is written.
    let table = match crontab_read() {
        Ok(t) => t,
        Err(e) if e.starts_with("cannot run crontab") => String::new(),
        Err(e) => return Err(e),
    };
    if table.lines().any(ours) {
        crontab_write(&strip_cron(&table))?;
        done.push("removed the crontab lines".into());
    }
    Ok(if done.is_empty() {
        "Nothing was installed.".into()
    } else {
        format!("The service is removed ({}). A daemon that is running now stops at its next restart or with `pkill -f 'agent-sync-cli daemon'`.", done.join(", "))
    })
}

/// A sentence saying what is installed and whether it runs.
pub fn status() -> Result<String, String> {
    let mut lines = Vec::new();
    if systemd_running() {
        let path = unit_path(UNIT)?;
        if path.exists() {
            let active = run("systemctl", &["--user", "is-active", UNIT])
                .unwrap_or_else(|_| "inactive\n".into());
            lines.push(format!(
                "systemd user unit {}: {}",
                path.display(),
                active.trim()
            ));
        } else {
            lines.push("systemd user unit: not installed".into());
        }
    }
    let n = crontab_read()
        .unwrap_or_default()
        .lines()
        .filter(|l| ours(l))
        .count();
    if n > 0 {
        lines.push(format!("crontab: {n} lines"));
    } else if !systemd_running() {
        lines.push("crontab: not installed".into());
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_crontab_counts_as_empty() {
        assert_eq!(
            crontab_decide(true, "0 * * * * x\n", ""),
            Ok("0 * * * * x\n".into())
        );
        assert_eq!(
            crontab_decide(false, "", "no crontab for alice\n"),
            Ok(String::new())
        );
        let e = crontab_decide(
            false,
            "",
            "crontab: error while loading: permission denied\n",
        )
        .unwrap_err();
        assert!(e.contains("permission denied"));
        assert!(crontab_decide(false, "", "").is_err());
    }

    #[test]
    fn the_unit_runs_the_daemon_and_restarts_it() {
        let t = unit_text(Path::new("/home/me/.local/bin/agent-sync-cli"));
        assert!(t.contains("ExecStart=\"/home/me/.local/bin/agent-sync-cli\" daemon\n"));
        assert!(t.contains("Restart=on-failure"));
        assert!(t.contains("WantedBy=default.target"));
        assert!(t.starts_with("[Unit]\n"));
    }

    #[test]
    fn the_unit_quotes_awkward_paths() {
        let t = unit_text(Path::new("/home/a b/50%/cli"));
        assert!(t.contains("ExecStart=\"/home/a b/50%%/cli\" daemon"));
    }

    #[test]
    fn cron_gets_a_boot_line_and_a_five_minute_line() {
        let lines = cron_lines(Path::new("/home/me/bin/agent-sync-cli"));
        assert_eq!(
            lines,
            vec![
                "@reboot '/home/me/bin/agent-sync-cli' daemon >/dev/null 2>&1 # agent-sync",
                "*/5 * * * * '/home/me/bin/agent-sync-cli' daemon >/dev/null 2>&1 # agent-sync",
            ]
        );
        assert!(cron_lines(Path::new("/it's/cli"))[0].contains(r"'/it'\''s/cli'"));
    }

    #[test]
    fn merging_keeps_other_lines_and_never_doubles_ours() {
        let exe = Path::new("/x/agent-sync-cli");
        let mine = "0 3 * * * backup.sh\n";
        let once = merge_cron(mine, exe);
        assert!(once.starts_with(mine));
        assert_eq!(once.lines().count(), 3);
        let twice = merge_cron(&once, Path::new("/y/agent-sync-cli"));
        assert_eq!(twice.lines().count(), 3);
        assert!(twice.contains("'/y/agent-sync-cli'") && !twice.contains("'/x/"));
        assert_eq!(strip_cron(&twice), mine);
        assert_eq!(strip_cron(""), "");
    }

    #[test]
    fn the_installed_unit_is_found_by_name_and_the_hints_use_it() {
        let d = std::env::temp_dir().join(format!("units-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(unit_in(&d), None);
        std::fs::write(d.join(OLD_UNIT), "").unwrap();
        assert_eq!(unit_in(&d), Some(OLD_UNIT));
        std::fs::write(d.join(UNIT), "").unwrap();
        assert_eq!(unit_in(&d), Some(UNIT));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn old_cron_lines_are_found_and_replaced_once() {
        let old =
            "@reboot '/x/claude-sync-cli' daemon >/dev/null 2>&1 # claude-sync\n0 3 * * * b.sh\n";
        assert!(has_old_cron(old));
        let moved = merge_cron(old, Path::new("/x/claude-sync-cli"));
        assert!(!has_old_cron(&moved));
        assert!(moved.contains("0 3 * * * b.sh") && moved.contains("# agent-sync"));
        assert_eq!(merge_cron(&moved, Path::new("/x/claude-sync-cli")), moved);
    }
}
