# Privacy and access

## Where your files are

- Your personal setup is in a private repo on your own GitHub account. A group's files are in the host's private repo and on the members' computers.
- No server of ours stores them. They are not end-to-end encrypted: GitHub, and anyone you give access to a repo, can read what is in it and its history.

## What the sign-in asks for

Sign-in uses GitHub's device flow and asks for two scopes:

- `repo`: to create the group's private repo on your account, invite members to it, accept invitations, and read and write the shared files. GitHub has no smaller scope that covers private repos.
- `read:user`: to read your GitHub login.

The app finds group repos by their `agent-sync-group` topic (or `claude-sync-group`, from before the rename). It does not read or change your other repos.

## Before you join a group

A group can share Claude Code plugins. A plugin runs code on every member's machine. Settings, hooks and skills from the group also change what Claude Code does on your computer. Only join groups whose members you trust, and only add people you trust to your own group.

## The details

- Your GitHub token is kept in the operating system's keychain (Windows Credential Manager, macOS Keychain, Linux Secret Service). The command line on a server has no keychain, so it keeps the token in a file only your user can read. It is never written to logs.
- Your group's files stay in the private repo on GitHub and on the members' computers. There is no Agent Sync server that stores them.
- **Personal memory is only yours.** It goes to a private repo on your own GitHub account, and only your own computers read it. It never goes into a group repo, and group members are never added to it. The app refuses to use the repo if it is made public. The same secret check runs before anything is pushed, and memory files over 256 KB stay on their computer.
- The desktop app reads updates straight from GitHub. The feedback form, and update checks from old versions, go through a small web service (the relay, in `relay/`). It uses your GitHub token to check who you are and, for feedback, to open the issue under your account. It does not save the token. If GitHub does not let your account open the issue, the app shows why; the report is never filed under anyone else's name.
- **Explain and Summarise use your Claude Code login.** The optional helper runs the `claude` command on your computer; there is no API key. The text is checked for secrets first and only sent when you click.
- **Feedback is public, its attachments are not.** The feedback form opens a public issue on this repo under your GitHub account. Anyone can read its title, the description and your GitHub username. The screenshot and the logs go to a private repo that only the maintainer can read, never into the issue. Logs are off by default; if you include them, tokens are removed but file paths and repo names can still show. Later the maintainer runs a triage script on their own computer, where the local Claude Code (their own Claude login, no API key) reads the report, its attachments and the code, and comments a summary with a fix plan on the issue as the triage GitHub App bot (never as the maintainer), without copying private details from the attachments.
- Before it shares a file, the app checks it for tokens and keys and refuses to share a file that has one. Tokens are also removed from the app's logs.
