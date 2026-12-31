//! Never deliver a group twice. A scheduled script can deliver a group on this computer in place
//! of the app: it keeps a clone of the group's repo in `~/.agent-sync/agent-sync-data` and stamps
//! `~/.agent-sync/applied` after each run. The app keeps such a group off here, shows it as on,
//! and reports no local edits for it. It never installs, starts or stops the script.
use crate::core::Core;
use crate::groups::{DEFAULT_REPO, OLD_DEFAULT_REPO};
use claude_sync_engine::traits::Store;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Set once the script was seen delivering everything (or by the 2.2 releases that set it up).
const K_DONE: &str = "runner/done";
/// An older stamp does not prove the script still runs (it stamps every few minutes).
const FRESH: Duration = Duration::from_secs(2 * 3600);

/// `owner/name` of the `origin` in a git config, for https and ssh addresses.
fn origin(config: &str) -> Option<(String, String)> {
    let url = config
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[remote \"origin\"]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .find_map(|l| l.strip_prefix("url")?.trim_start().strip_prefix('='))?
        .trim()
        .trim_end_matches('/');
    let mut parts = url
        .strip_suffix(".git")
        .unwrap_or(url)
        .rsplit(['/', ':'])
        .map(str::to_lowercase);
    let name = parts.next().filter(|s| !s.is_empty())?;
    let owner = parts.next().filter(|s| !s.is_empty())?;
    Some((owner, name))
}

/// The same repo, also when one side still has the default name from before the rename.
fn same_repo(repo: &str, (owner, name): &(String, String)) -> bool {
    let repo = repo.to_lowercase();
    let is_default = |n: &str| n == DEFAULT_REPO || n == OLD_DEFAULT_REPO;
    repo.split_once('/')
        .is_some_and(|(o, n)| o == owner && (n == name || (is_default(n) && is_default(name))))
}

/// The script applied everything (`<sha> all`), skills too, within the last 2 hours.
fn delivers_all(dir: &Path) -> bool {
    let f = dir.join("applied");
    let fresh = std::fs::metadata(&f)
        .and_then(|m| m.modified())
        .is_ok_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d < FRESH));
    fresh
        && dir.join("skills-ok").is_file()
        && std::fs::read_to_string(&f).is_ok_and(|t| t.split_whitespace().nth(1) == Some("all"))
}

impl Core {
    fn script_dir(&self) -> PathBuf {
        self.env.home.join(".agent-sync")
    }

    fn script_done(&self) -> bool {
        matches!(Store::read(&self.db, K_DONE), Ok(Some(b)) if !b.is_empty())
    }

    fn script_clones(&self, repo: &str) -> bool {
        std::fs::read_to_string(self.script_dir().join(DEFAULT_REPO).join(".git/config"))
            .ok()
            .and_then(|c| origin(&c))
            .is_some_and(|o| same_repo(repo, &o))
    }

    /// The scheduled script on this computer delivers this group.
    pub(crate) fn script_group(&self, repo: &str) -> bool {
        self.script_done() && self.script_clones(repo)
    }

    /// When the scheduled script last applied the group: the time of its `applied` stamp.
    pub(crate) fn script_synced_at(&self) -> Option<i64> {
        let t = std::fs::metadata(self.script_dir().join("applied"))
            .and_then(|m| m.modified())
            .ok()?;
        Some(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)
    }

    /// Every pass and every join: the app never delivers the script's group too, whatever a saved
    /// or synced choice says.
    pub(crate) fn script_heal(&self) {
        let done = self.script_done();
        if !done && !delivers_all(&self.script_dir()) {
            return;
        }
        for g in self.db.groups().unwrap_or_default() {
            if self.script_clones(&g.repo) {
                if !done {
                    let _ = Store::write(&self.db, K_DONE, b"1");
                }
                let _ = self.db.set_group_off(&g.repo, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_origin_is_read_from_https_and_ssh_addresses() {
        let want = Some(("ann".to_string(), "agent-sync-data".to_string()));
        for url in [
            "https://github.com/Ann/agent-sync-data",
            "https://github.com/Ann/agent-sync-data.git",
            "https://github.com/Ann/agent-sync-data/",
            "git@github.com:Ann/agent-sync-data.git",
            "ssh://git@github.com/Ann/agent-sync-data.git",
        ] {
            let c = format!("[core]\n\tbare = false\n[remote \"origin\"]\n\turl = {url}\n\tfetch = x\n[branch \"main\"]\n");
            assert_eq!(origin(&c), want, "{url}");
        }
        assert_eq!(origin("[remote \"other\"]\n\turl = https://x/a/b\n"), None);
        assert_eq!(origin(""), None);
    }

    #[test]
    fn a_repo_matches_under_its_default_name_from_before_or_after_the_rename() {
        let o = ("ann".to_string(), "agent-sync-data".to_string());
        assert!(same_repo("Ann/agent-sync-data", &o));
        assert!(same_repo("ann/claude-sync-data", &o));
        assert!(!same_repo("ann/team", &o));
        assert!(!same_repo("zed/agent-sync-data", &o));
        let custom = ("ann".to_string(), "team".to_string());
        assert!(same_repo("ann/team", &custom));
        assert!(!same_repo("ann/agent-sync-data", &custom));
    }
}
