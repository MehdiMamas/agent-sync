//! The script runner (agent-sync-data, scripts/install-agent-sync.sh) owns these names; nothing
//! this program installs may equal or overwrite one of them (a runner unit was once overwritten
//! by the daemon unit). Names compare without case, as Windows task names do.
use agent_sync_cli::service::{UNIT, UNIT_MARK};
use agent_sync_fs::tasks::{LAUNCHD_PREFIX, LOGIN_ITEM, SYSTEMD_PREFIX, TASK_FOLDER};

const RUNNER: [&str; 4] = [
    "agent-sync.service",
    "agent-sync.timer",
    "dev.agent-sync",
    "AgentSync",
];

#[test]
fn nothing_this_program_installs_has_a_name_the_script_runner_uses() {
    let id = "x";
    let ours = [
        UNIT.to_string(),
        LOGIN_ITEM.to_string(),
        format!("{LAUNCHD_PREFIX}{id}"),
        format!("{LAUNCHD_PREFIX}{id}.plist"),
        format!("{SYSTEMD_PREFIX}{id}.service"),
        format!("{SYSTEMD_PREFIX}{id}.timer"),
        format!("{TASK_FOLDER}{id}"),
        // the plist and unit of the login item and the daemon
        format!("{LOGIN_ITEM}.plist"),
        format!("{LOGIN_ITEM}.desktop"),
    ];
    for n in &ours {
        for r in RUNNER {
            assert!(!n.eq_ignore_ascii_case(r), "{n} is the runner's {r}");
        }
    }
    assert!(UNIT.ends_with(".service") && UNIT != "agent-sync.service");
}

#[test]
fn a_unit_we_write_carries_the_mark_that_lets_us_tell_ours_from_theirs() {
    let t = agent_sync_cli::service::unit_text(std::path::Path::new("/x/agent-sync-cli"));
    assert_eq!(t.lines().next(), Some(UNIT_MARK));
}
