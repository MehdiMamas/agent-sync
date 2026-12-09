//! Quiet notices: only kinds that ask something of the person stay unread.
use claude_sync_store::Db;

const INFO: &[&str] = &[
    "plugins", "update", "rename", "group", "runner", "settings", "job", "feedback",
];

#[test]
fn informational_kinds_are_stored_read_and_actionable_ones_unread() {
    let d = tempfile::tempdir().unwrap();
    let db = Db::open(&d.path().join("s.db")).unwrap();
    for k in INFO.iter().chain(Db::ACTIONABLE) {
        db.add_notification(k, k, None, 1).unwrap();
    }
    for n in db.notifications(100).unwrap() {
        assert_eq!(n.read, INFO.contains(&n.kind.as_str()), "{}", n.kind);
    }
    assert_eq!(
        db.unread_notifications().unwrap() as usize,
        Db::ACTIONABLE.len()
    );
}

#[test]
fn the_upgrade_marks_old_informational_notices_read() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("s.db");
    drop(Db::open(&p).unwrap());
    let c = rusqlite::Connection::open(&p).unwrap();
    let v: u32 = c
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    c.pragma_update(None, "user_version", v - 1).unwrap(); // as before the migration
    for k in INFO.iter().chain(Db::ACTIONABLE) {
        c.execute(
            "INSERT INTO notifications (kind, text, read) VALUES (?1, ?1, 0)",
            [k],
        )
        .unwrap();
    }
    drop(c);
    let db = Db::open(&p).unwrap();
    assert_eq!(
        db.unread_notifications().unwrap() as usize,
        Db::ACTIONABLE.len()
    );
}

#[test]
fn failures_stay_actionable_even_when_their_info_twin_is_quiet() {
    for k in [
        "group-error",
        "feedback-error",
        "job-error",
        "settings-error",
    ] {
        assert!(Db::ACTIONABLE.contains(&k), "{k}");
    }
}
