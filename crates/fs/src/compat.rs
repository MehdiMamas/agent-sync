//! The rename from claude-sync to agent-sync: the old
//! environment variable names still work, and `migrate` moves an old install to the new names
//! on first run, once and without losing anything. Every step checks before it acts, so a
//! second run changes nothing, and a step that fails is left for the next start.
use crate::disk::{default_state, Home};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The new name of an environment variable, else the old one (one warning per name and run).
/// An empty value counts as unset.
pub fn env_var(new: &'static str, old: &'static str) -> Option<OsString> {
    let get = |k| std::env::var_os(k).filter(|v| !v.is_empty());
    if let Some(v) = get(new) {
        return Some(v);
    }
    let v = get(old)?;
    static WARNED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    if let Ok(mut w) = WARNED.lock() {
        if !w.contains(&old) {
            w.push(old);
            tracing::warn!("{old} is the old name of {new}; set {new} instead");
        }
    }
    Some(v)
}

/// Where v2.2.7 kept its state: `~/.claude-sync`, or `~/.claude-sync/app` when
/// `~/.claude-sync/.git` exists (a v0 clone that could not be moved).
pub fn old_state(home: &Path) -> PathBuf {
    let dir = home.join(".claude-sync");
    if dir.join(".git").exists() {
        dir.join("app")
    } else {
        dir
    }
}

/// What `migrate` did, one line each, for the log.
pub type Report = Vec<String>;

/// First run after the rename: the state folder, the database name, the log names, the ssh
/// peers file. A state folder set by `AGENT_SYNC_HOME` stays where the person put it; only the
/// files in it get their new names. Run it before anything opens the state folder; the caller
/// logs the report once logging is up.
///
/// `Err`: the old folder could not be moved. Then nothing may create or fill the new folder
/// (the next start would see "both exist" and never move the data), so the caller stops and
/// the next start tries again.
pub fn migrate(home: &Home) -> Result<Report, String> {
    let mut done = Report::new();
    if home.state == default_state(&home.home) {
        migrate_state(&home.home, &home.state, &mut done)?;
    }
    rename_files(&home.state, &mut done);
    migrate_ssh(&home.ssh, &mut done);
    Ok(done)
}

fn migrate_state(home: &Path, new: &Path, done: &mut Report) -> Result<(), String> {
    let old = old_state(home);
    if old.is_dir() && !new.exists() {
        match move_dir(&old, new) {
            Ok(()) => done.push(format!("{} -> {}", old.display(), new.display())),
            Err(e) => {
                return Err(format!(
                    "cannot move {} to {}: {e}. Nothing was changed; it is tried again at the next start",
                    old.display(),
                    new.display()
                ));
            }
        }
    } else if old.is_dir() && new.exists() {
        static ONCE: Mutex<bool> = Mutex::new(false);
        if let Ok(mut said) = ONCE.lock() {
            if !*said {
                *said = true;
                tracing::info!(
                    "{} and {} both exist; using the new one, the old one is left alone",
                    old.display(),
                    new.display()
                );
            }
        }
    }
    Ok(())
}

/// The database and the logs in the state folder. Without this a folder that still has
/// `claude-sync.db` would start with an empty database.
fn rename_files(new: &Path, done: &mut Report) {
    if let Ok(logs) = std::fs::read_dir(new.join("logs")) {
        for f in logs.flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            if let Some(rest) = name.strip_prefix("claude-sync.") {
                let to = f.path().with_file_name(format!("agent-sync.{rest}"));
                if !to.exists() && std::fs::rename(f.path(), &to).is_ok() {
                    done.push(format!("{name} renamed"));
                }
            }
        }
    }
    for suffix in ["", "-wal", "-shm"] {
        let from = new.join(format!("claude-sync.db{suffix}"));
        let to = new.join(format!("agent-sync.db{suffix}"));
        if from.is_file() && !to.exists() && std::fs::rename(&from, &to).is_ok() {
            done.push(format!("{} renamed", from.display()));
        }
    }
}

fn migrate_ssh(ssh: &Path, done: &mut Report) {
    let (old, new) = (ssh.join("claude-sync.conf"), ssh.join("agent-sync.conf"));
    if old.is_file() && !new.exists() && std::fs::rename(&old, &new).is_ok() {
        done.push(format!("{} -> {}", old.display(), new.display()));
    }
    let config = ssh.join("config");
    let Ok(text) = std::fs::read_to_string(&config) else {
        return;
    };
    if text.lines().any(|l| l.trim() == "Include claude-sync.conf") && new.exists() {
        let fixed: String = text
            .split_inclusive('\n')
            .map(|l| {
                if l.trim() == "Include claude-sync.conf" {
                    l.replace("claude-sync.conf", "agent-sync.conf")
                } else {
                    l.to_string()
                }
            })
            .collect();
        if crate::atomic::write_atomic(&config, fixed.as_bytes()).is_ok() {
            done.push(format!("{}: Include line", config.display()));
        }
    }
}

/// `from` to `to`: a rename, else (another disk) a full copy, checked file by file, and only
/// then the old folder is removed.
fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {
            let result = copy_dir(from, to).and_then(|()| same_tree(from, to));
            if let Err(e) = result {
                let _ = std::fs::remove_dir_all(to);
                return Err(e);
            }
            std::fs::remove_dir_all(from)
        }
        Err(e) => Err(e),
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

fn digest(p: &Path) -> std::io::Result<[u8; 32]> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    std::io::copy(&mut std::fs::File::open(p)?, &mut h)?;
    Ok(h.finalize().into())
}

/// Every file of `a` is in `b` with the same bytes (length first, then a streamed hash).
fn same_tree(a: &Path, b: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(a)? {
        let entry = entry?;
        let other = b.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            same_tree(&entry.path(), &other)?;
        } else if std::fs::metadata(&other)?.len() != entry.metadata()?.len()
            || digest(&other)? != digest(&entry.path())?
        {
            return Err(std::io::Error::other("the copy differs from the original"));
        }
    }
    Ok(())
}

/// macOS: an updated bundle stays at `.../claude-sync.app` (the updater extracts into the
/// existing path). `Some((old bundle, new bundle))` when `exe` runs from a bundle called
/// `claude-sync.app` and `Agent Sync.app` is not beside it yet.
pub fn bundle_rename(exe: &Path, exists: impl Fn(&Path) -> bool) -> Option<(PathBuf, PathBuf)> {
    let old = exe
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "claude-sync.app"))?;
    let new = old.with_file_name("Agent Sync.app");
    (!exists(&new)).then(|| (old.to_path_buf(), new))
}

/// `exe` as it is after the bundle `old` was renamed to `new`.
pub fn in_bundle(exe: &Path, old: &Path, new: &Path) -> PathBuf {
    new.join(exe.strip_prefix(old).unwrap_or(exe))
}
