//! Where the sign-in lives. The keychain (service `agent-sync`): account `@current` holds the
//! login (`@` cannot occur in a GitHub login), account `<login>` holds that login's tokens as
//! the bare access token (the 0.1.1 layout) or as JSON; both load (v2-Cutover). The headless
//! CLI keeps `{login, tokens}` in `~/.agent-sync/token`, mode 0600. Nothing here logs a token.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const SERVICE: &str = "agent-sync";
/// The keychain service of v2.2.4; `migrate` copies its sign-in to `SERVICE` once.
pub const OLD_SERVICE: &str = "claude-sync";
const CURRENT: &str = "@current";

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token_expires_at: Option<i64>,
}

// Never print a secret, even in a debug dump.
impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tokens(..)")
    }
}

impl Tokens {
    pub fn plain(access_token: &str) -> Self {
        Tokens {
            access_token: access_token.into(),
            refresh_token: None,
            expires_at: None,
            refresh_token_expires_at: None,
        }
    }

    /// Bare token when it neither refreshes nor expires, else JSON.
    pub fn to_secret(&self) -> String {
        if self.refresh_token.is_none() && self.expires_at.is_none() {
            return self.access_token.clone();
        }
        serde_json::to_string(self).unwrap_or_else(|_| self.access_token.clone())
    }

    /// JSON when it starts with `{` and parses, else the whole text is the token.
    pub fn from_secret(secret: &str) -> Self {
        let s = secret.trim();
        if s.starts_with('{') {
            if let Ok(t) = serde_json::from_str(s) {
                return t;
            }
        }
        Tokens::plain(s)
    }

    /// A refresh token and a known expiry within five minutes.
    pub fn refresh_due(&self, now: i64) -> bool {
        matches!((&self.refresh_token, self.expires_at), (Some(_), Some(e)) if now + 300 >= e)
    }
}

/// Where secrets go: the OS keychain in the app, a map in tests.
pub trait SecretStore {
    fn get(&self, account: &str) -> Result<Option<String>>;
    fn set(&self, account: &str, secret: &str) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
}

/// `(login, tokens)` of the signed-in account; a keychain error is an error, not signed out.
pub fn load(store: &impl SecretStore) -> Result<Option<(String, Tokens)>> {
    let Some(login) = store.get(CURRENT)? else {
        return Ok(None);
    };
    Ok(store.get(&login)?.map(|s| (login, Tokens::from_secret(&s))))
}

/// One write holds the whole token set, so a refresh never leaves a mismatched pair.
pub fn save(store: &impl SecretStore, login: &str, tokens: &Tokens) -> Result<()> {
    if let Some(old) = store.get(CURRENT)? {
        if old != login {
            store.delete(&old)?;
        }
    }
    store.set(login, &tokens.to_secret())?;
    store.set(CURRENT, login)
}

pub fn delete(store: &impl SecretStore) -> Result<()> {
    if let Some(login) = store.get(CURRENT)? {
        store.delete(&login)?;
    }
    store.delete(CURRENT)
}

/// Move the sign-in from the old store to the new one when the new one has none: write, read
/// back, and only then delete the old items. Any failure returns an error with the old items
/// untouched, so the next start tries again. `Ok(true)`: moved.
pub fn migrate(new: &impl SecretStore, old: &impl SecretStore) -> Result<bool> {
    if new.get(CURRENT)?.is_some() {
        return Ok(false);
    }
    let Some(login) = old.get(CURRENT)? else {
        return Ok(false);
    };
    let Some(secret) = old.get(&login)? else {
        return Ok(false);
    };
    new.set(&login, &secret)?;
    new.set(CURRENT, &login)?;
    let copied = new.get(&login)?.as_deref() == Some(secret.as_str())
        && new.get(CURRENT)?.as_deref() == Some(login.as_str());
    if !copied {
        return Err(Error::Invalid(
            "keychain: the copy does not read back; the old sign-in stays".into(),
        ));
    }
    old.delete(&login)?;
    old.delete(CURRENT)?;
    Ok(true)
}

#[cfg(feature = "keychain")]
pub struct Keychain;

/// The v2.2.4 service, only for `migrate_keychain`.
#[cfg(feature = "keychain")]
struct OldKeychain;

#[cfg(feature = "keychain")]
fn entry(service: &str, account: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(service, account).map_err(|e| Error::Invalid(format!("keychain: {e}")))
}

#[cfg(feature = "keychain")]
fn kc_get(service: &str, account: &str) -> Result<Option<String>> {
    match entry(service, account)?.get_password() {
        Ok(s) => Ok(Some(s)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Error::Invalid(format!("keychain: {e}"))),
    }
}

#[cfg(feature = "keychain")]
fn kc_set(service: &str, account: &str, secret: &str) -> Result<()> {
    entry(service, account)?
        .set_password(secret)
        .map_err(|e| Error::Invalid(format!("keychain: {e}")))
}

#[cfg(feature = "keychain")]
fn kc_delete(service: &str, account: &str) -> Result<()> {
    match entry(service, account)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Error::Invalid(format!("keychain: {e}"))),
    }
}

#[cfg(feature = "keychain")]
impl SecretStore for OldKeychain {
    fn get(&self, account: &str) -> Result<Option<String>> {
        kc_get(OLD_SERVICE, account)
    }
    fn set(&self, account: &str, secret: &str) -> Result<()> {
        kc_set(OLD_SERVICE, account, secret)
    }
    fn delete(&self, account: &str) -> Result<()> {
        kc_delete(OLD_SERVICE, account)
    }
}

/// First run after the rename: the sign-in under the old keychain service moves to `SERVICE`.
/// A keychain that cannot be read (no login session) leaves everything as it is for the next run.
#[cfg(feature = "keychain")]
pub fn migrate_keychain() -> Result<bool> {
    migrate(&Keychain, &OldKeychain)
}

/// Without the keychain feature (the headless CLI) there is no keychain item to move.
#[cfg(not(feature = "keychain"))]
pub fn migrate_keychain() -> Result<bool> {
    Ok(false)
}

#[cfg(feature = "keychain")]
impl SecretStore for Keychain {
    fn get(&self, account: &str) -> Result<Option<String>> {
        kc_get(SERVICE, account)
    }
    fn set(&self, account: &str, secret: &str) -> Result<()> {
        kc_set(SERVICE, account, secret)
    }
    fn delete(&self, account: &str) -> Result<()> {
        kc_delete(SERVICE, account)
    }
}

/// The CLI's file (`~/.agent-sync/token`), the same JSON as v1.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Saved {
    pub login: String,
    pub tokens: Tokens,
}

/// `None`: no file. An unreadable file is an error, never a silent sign-out.
pub fn file_load(path: &Path) -> Result<Option<Saved>> {
    match std::fs::read(path) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| Error::Invalid(format!("{} is not valid: {e}", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::Invalid(format!(
            "cannot read {}: {e}",
            path.display()
        ))),
    }
}

/// Whole file through a temp file, mode 0600, so a crash never leaves half a token.
pub fn file_save(path: &Path, saved: &Saved) -> Result<()> {
    use std::io::Write;
    let err = |e: std::io::Error| Error::Invalid(format!("cannot write {}: {e}", path.display()));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(saved).map_err(|e| Error::Invalid(e.to_string()))?;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&tmp).map_err(err)?;
    let done = f.write_all(&bytes).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = done.and_then(|_| std::fs::rename(&tmp, path)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err(e));
    }
    Ok(())
}

pub fn file_delete(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::Invalid(format!(
            "cannot remove {}: {e}",
            path.display()
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mem(RefCell<HashMap<String, String>>);
    impl SecretStore for Mem {
        fn get(&self, a: &str) -> Result<Option<String>> {
            Ok(self.0.borrow().get(a).cloned())
        }
        fn set(&self, a: &str, s: &str) -> Result<()> {
            self.0.borrow_mut().insert(a.into(), s.into());
            Ok(())
        }
        fn delete(&self, a: &str) -> Result<()> {
            self.0.borrow_mut().remove(a);
            Ok(())
        }
    }

    /// A store whose reads fail, like a keychain with no login session.
    struct Locked;
    impl SecretStore for Locked {
        fn get(&self, _: &str) -> Result<Option<String>> {
            Err(Error::Invalid("keychain: locked".into()))
        }
        fn set(&self, _: &str, _: &str) -> Result<()> {
            Err(Error::Invalid("keychain: locked".into()))
        }
        fn delete(&self, _: &str) -> Result<()> {
            Err(Error::Invalid("keychain: locked".into()))
        }
    }

    #[test]
    fn the_old_keychain_item_is_copied_read_back_and_only_then_deleted() {
        let (new, old) = (Mem::default(), Mem::default());
        old.set(CURRENT, "octo").unwrap();
        old.set("octo", r#"{"access_token":"a","refresh_token":"r"}"#)
            .unwrap();
        assert!(migrate(&new, &old).unwrap());
        let (login, t) = load(&new).unwrap().unwrap();
        assert_eq!(
            (login.as_str(), t.refresh_token.as_deref()),
            ("octo", Some("r"))
        );
        assert!(old.get(CURRENT).unwrap().is_none() && old.get("octo").unwrap().is_none());
        // a second run changes nothing
        assert!(!migrate(&new, &old).unwrap());
        assert!(load(&new).unwrap().is_some());
    }

    #[test]
    fn a_new_item_wins_and_the_old_one_is_left_alone() {
        let (new, old) = (Mem::default(), Mem::default());
        save(&new, "new", &Tokens::plain("n")).unwrap();
        save(&old, "old", &Tokens::plain("o")).unwrap();
        assert!(!migrate(&new, &old).unwrap());
        assert_eq!(load(&new).unwrap().unwrap().0, "new");
        assert_eq!(load(&old).unwrap().unwrap().0, "old");
    }

    #[test]
    fn a_failed_read_or_write_never_deletes_the_old_item() {
        let old = Mem::default();
        save(&old, "octo", &Tokens::plain("t")).unwrap();
        assert!(migrate(&Locked, &old).is_err());
        assert!(load(&old).unwrap().is_some(), "old item kept");
        // reading the old store fails: nothing happens either
        assert!(migrate(&Mem::default(), &Locked).is_err());
    }

    #[test]
    fn reads_both_v1_layouts() {
        let m = Mem::default();
        m.set(CURRENT, "octo").unwrap();
        m.set("octo", "gho_bare\n").unwrap();
        let (login, t) = load(&m).unwrap().unwrap();
        assert_eq!(
            (login.as_str(), t.access_token.as_str()),
            ("octo", "gho_bare")
        );
        assert_eq!(t.refresh_token, None);
        m.set(
            "octo",
            r#"{"access_token":"a","refresh_token":"r","expires_at":5}"#,
        )
        .unwrap();
        let t = load(&m).unwrap().unwrap().1;
        assert_eq!(t.refresh_token.as_deref(), Some("r"));
        assert_eq!(t.refresh_token_expires_at, None);
    }

    #[test]
    fn writes_the_v1_layouts_and_replaces_the_old_login() {
        let m = Mem::default();
        save(&m, "a", &Tokens::plain("t1")).unwrap();
        assert_eq!(m.get("a").unwrap().as_deref(), Some("t1"));
        let mut t = Tokens::plain("t2");
        t.refresh_token = Some("r".into());
        save(&m, "b", &t).unwrap();
        assert_eq!(m.get("a").unwrap(), None);
        assert!(m.get("b").unwrap().unwrap().starts_with('{'));
        delete(&m).unwrap();
        assert!(load(&m).unwrap().is_none());
    }

    #[test]
    fn refresh_is_due_five_minutes_ahead_only_with_a_refresh_token() {
        let mut t = Tokens::plain("a");
        t.expires_at = Some(1000);
        assert!(!t.refresh_due(1000));
        t.refresh_token = Some("r".into());
        assert!(!t.refresh_due(699));
        assert!(t.refresh_due(700));
    }

    #[test]
    fn token_file_is_private_and_round_trips() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("state").join("token");
        assert!(file_load(&p).unwrap().is_none());
        let s = Saved {
            login: "octo".into(),
            tokens: Tokens::plain("gho_x"),
        };
        file_save(&p, &s).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        assert_eq!(file_load(&p).unwrap().unwrap().tokens.access_token, "gho_x");
        std::fs::write(&p, "nope").unwrap();
        assert!(file_load(&p).is_err());
        file_delete(&p).unwrap();
        file_delete(&p).unwrap();
    }
}
