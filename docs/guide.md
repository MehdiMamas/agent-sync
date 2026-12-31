# Guide

How to use Agent Sync, one part at a time. New here? Start with the [README](../README.md).

- [Your own computers](#your-own-computers)
- [Groups with friends](#groups-with-friends)
- [Reviewing changes to the shared instructions](#reviewing-changes-to-the-shared-instructions)
- [Conflicts between groups](#conflicts-between-groups)
- [Scheduled jobs](#scheduled-jobs)
- [Servers and WSL](#servers-and-wsl)
- [SSH between your own computers](#ssh-between-your-own-computers)
- [Notifications](#notifications)

## Your own computers

Turn on **Personal memory** in **Settings → Personal**. The app makes a private repo on your GitHub account, `<your login>/agent-sync-personal` (older installs keep `claude-sync-personal`), and syncs through it:

| Syncs | Does not sync yet |
| --- | --- |
| Your own `CLAUDE.md` text | Your personal skills, agents and commands |
| Claude's memories for each project | Chats and sessions |
| Your `settings.json`, without values that only fit one machine | Sign-ins, tokens and keys |
| Plugin state in `~/.claude/personal-state` | Memory files over 256 KB |

- **Another computer:** sign in with the same GitHub account and it joins by itself. Turn off **New devices join automatically** if you don't want that.
- **Timing:** your edits are saved to the repo at most once an hour, and changes from your other computers arrive at every check. **Sync now** and quitting the app save at once.
- **Same file changed on two computers:** the version in the repo is used and yours is saved next to it. Memory index files (`MEMORY.md`) are merged line by line.
- **Turning it off turns it off on all your computers.** Your files and the repo stay as they are.
- **Backups:** before the app changes one of your own files for the first time, it saves a copy in `~/.agent-sync/app/backups/`.

## Groups with friends

A group is a private GitHub repo with the shared files. The person who creates it is the host.

1. **Create.** Click **New group**, give it a name and click **Create group**. The group starts empty.
2. **Add the first files.** The window has no button for this yet ([#308](https://github.com/MehdiMamas/agent-sync/issues/308)). Clone the group's repo, add a `CLAUDE.md` or a `skills/<name>/` folder, and push. [The layout](architecture.md#4-group-repo) lists what a group can hold. Check for anything personal first: everyone in the group will see it, and the app's secret check does not run on files you push yourself.
3. **Invite.** Open the group's **Members** tab and add your friends' GitHub logins. GitHub sends each of them an invitation. Only the host adds or removes members.
4. **Join.** Your friend installs Agent Sync, signs in and clicks **Accept** under **Invitations**.
5. **Change.** When you edit a shared file, it shows up on the **Contents** tab under **Local edits**. Click **Share** to send it to the group, **Keep mine** to keep it to yourself, or **Undo** to get the group's version back.
6. **Propose.** Only the host changes a group. When a member clicks **Share**, it becomes a proposal, which is a pull request on the group repo, and the host merges or declines it.

**What GitHub enforces.** The app never pushes a member's change to the group. The host's app also adds a rule to the repo so only the host can change its main branch. GitHub may refuse that rule for a private repo on a free plan, and on a personal account an invited friend can have write access on GitHub itself. The app tells the host when the rule is missing.

**Copy to group**, in the same list as your local edits, copies the lines of one group's `CLAUDE.md` to another group.

When two people change the same file at once, the group's version is used and yours is saved. Find it in **Settings → Advanced**, under the conflicts saved by Agent Sync.

## Reviewing changes to the shared instructions

By default, changes to a group's `CLAUDE.md` apply on your computers without asking. To see them first, open the group's **Review** tab and set **Your choice for this group**:

| Choice | What happens |
| --- | --- |
| **Review first** | Nothing changes in your copy until you accept it |
| **Follow group** (the default) | Does what the host chose for the group. A new group accepts without review |
| **Auto-accept** | Always applies changes at once |

When a change waits for you, the **Review** tab shows its lines and who made it. Click **Accept all**, **Choose lines** or **Decline**.

- Declining only affects you: it never undoes the change for the rest of the group, and you are not asked about it again.
- Your own changes, from any of your computers, apply at once.
- Each group is reviewed on its own, so deleting a line in one group never removes it from another.
- Only `CLAUDE.md` is reviewed. Skills, agents, commands and settings from the group apply without asking.
- The first version of a group's `CLAUDE.md` arrives without a review, when you join.

## Conflicts between groups

- **Instructions.** When a line in a group's `CLAUDE.md` repeats or contradicts your own, the group's **Review** tab shows both as a **Clash**. **Keep mine** leaves the group's line out for you only. **Use the group line** keeps the group's text. **Edit line** changes the line for everyone in the group.
- **Settings.** When two groups set the same setting differently, the first group's value is used. **Settings → Advanced** lists the ones that were not applied.

The check compares words; it does not ask Claude what the rules mean.

## Scheduled jobs

A group repo can hold a `schedules.json` that asks Claude Code to run a prompt on a schedule, for example a weekly refresh of everyone's setup. The tray app registers a job with Task Scheduler (Windows), launchd (macOS) or a systemd user timer (Linux) only after you accept it on the group's screen, which shows the prompt, its options, the permission mode and the schedule. Any change to the job needs your OK again, and each job has an on/off toggle. If you trust a group, you can let its jobs run without asking (off by default, per device); you then get a notification for each new or changed job instead. The app also installs the plugins a group turns on (`claude plugin install`) and shows on the group screen any it could not install. Details are in [docs/architecture.md](architecture.md) §17 and §18.

## Servers and WSL

The headless `agent-sync-cli` needs no display. Install it with no sudo:

```sh
curl -fsSL https://raw.githubusercontent.com/MehdiMamas/agent-sync/main/scripts/install-cli.sh | bash
agent-sync-cli login            # shows a code to enter at github.com/login/device
agent-sync-cli join <owner/repo>
agent-sync-cli service install  # keeps it syncing (systemd user unit, or cron)
```

Before the first join it backs up your `CLAUDE.md` to `~/.agent-sync/app/backup/` and removes group text you had pasted into it. `agent-sync-cli update` installs newer releases. Run `agent-sync-cli` with no arguments for every command.

To complete the commands with Tab, add one line for your shell:

```sh
echo 'source <(agent-sync-cli completions bash)' >> ~/.bashrc
echo 'source <(agent-sync-cli completions zsh)' >> ~/.zshrc    # after the line with compinit
agent-sync-cli completions fish > ~/.config/fish/completions/agent-sync-cli.fish
```

The app's own command `agent-sync` has the same: `agent-sync completions bash`.

## SSH between your own computers

Turn on SSH between your own computers with `agent-sync-cli ssh enable` (or `agent-sync ssh enable`, the same in the app). Each of your computers then publishes its public key and name through your personal repo, and the others add them: the key goes into a marked block of `~/.ssh/authorized_keys` (only from Tailscale addresses, no agent or X11 forwarding) and the name into `~/.ssh/agent-sync.conf`, which `~/.ssh/config` includes on its first line. After the next sync you can type `ssh mac` or `ssh pc`; change this computer's name with `ssh alias <name>`. It needs Tailscale (or a reachable host name) and the SSH server turned on (macOS: Remote Login). The choice is for all your computers; `ssh disable` removes everything it wrote. Personal memory sync must be on, since the records travel through it. Windows gets the names but its `authorized_keys` is not changed.

## Notifications

You get a popup only when something needs you, such as signing in again or a real conflict. Everything that needs you is also on the **Notifications** page in the side menu, and **Settings → Notifications** controls the popups.
