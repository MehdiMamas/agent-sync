# What we tried

The whole idea, what worked, what didn't, what we changed, and what nobody has tried yet. If you want to help, start from the last section.

## The idea

You set up Claude Code once: your instructions, your settings, what Claude remembers about you. Then you sit at another computer and none of it is there.

Agent Sync started from the other end, as a way for friends to share one setup through a private GitHub repo. Using it every day showed that the first need is simpler: **one person, several computers**. Sharing with friends comes second, for the parts you choose. The app works for both, but parts of it still show their group-first beginning.

Three rules have held from the start:

- Your files live in a private GitHub repo you own, not on a server of ours.
- You can choose to review other people's changes to your instructions before they apply.
- A file that looks like it holds a password or key is not shared.

## What worked

- **GitHub as the storage.** History, access control and private repos come for free, and there is no server to run or pay for.
- **Accepting or declining single changes.** You can take one line of a friend's `CLAUDE.md` change and leave another. Similar tools mostly copy whole files.
- **Keeping both versions.** When two computers change the same file, the losing version is saved next to it. Nothing is silently lost.
- **One engine for the window and the command line.** A server follows the same rules as a desktop.
- **Downloading only what changed.** File downloads on one busy Mac went from about 1,340 an hour to 30 ([#281](https://github.com/MehdiMamas/agent-sync/issues/281)).
- **Signing back in by itself.** When Windows lost its saved passwords after an update, the app used to ask you to sign in again. Now it can reuse your GitHub command line sign-in, for the same account only.

## What didn't work

- **Telling you about everything.** One install showed 282 notifications in 30 days, and 249 of them needed nothing from you ([#292](https://github.com/MehdiMamas/agent-sync/issues/292)).
- **Saving every few minutes.** Personal sync made a commit every few minutes, which filled the history and used up GitHub's hourly limit.
- **Two things delivering the same rules.** For one group, a scheduled script took over from the app. For a while both could deliver, so Claude read the rules twice ([#286](https://github.com/MehdiMamas/agent-sync/issues/286)).
- **Code for one group inside everyone's app.** That move was built into the app itself, so every install carried it.
- **Installing plugins over SSH.** People without an SSH key on GitHub could not get their group's plugins.
- **Tests that wait a fixed time.** They passed on a fast computer and failed on a busy one.
- **A new window without everything the old one had.** The 2.0 window has no button to add the first instructions or skills to a group, so today you add them with git ([#308](https://github.com/MehdiMamas/agent-sync/issues/308)).

## What we changed, and why

| Change | Why |
| --- | --- |
| Rebuilt the app from scratch for 2.0 | The first version had grown without a plan. We wrote down every screen and feature first, then checked the new one against that list |
| Renamed from claude-sync to Agent Sync, first the name in 2.1, then the files and folders in 2.3 ([#291](https://github.com/MehdiMamas/agent-sync/pull/291)) | It should not be tied to one tool |
| Personal sync saves at most once an hour | Fewer commits and fewer requests. **Sync now** still saves at once |
| Popups only when you must act | The rest stays in the app |
| Plugins install over HTTPS | No SSH key needed |
| Removed the code that moved one group to a script | A small check stays, so a group is never delivered twice |
| Tests wait for the event, not the clock | They give the same answer on a slow computer |

## What we haven't tried

- **A preview on the second computer.** Today it joins and syncs. Showing exactly what would arrive, before the first write, is part of the redesign in [#300](https://github.com/MehdiMamas/agent-sync/issues/300).
- **Syncing your personal skills, agents and commands.** Only groups carry those today ([#312](https://github.com/MehdiMamas/agent-sync/issues/312)).
- **Codex or any other tool.** The app only knows Claude Code's files.
- **Uploading many files in one request.** Each changed file is still its own upload ([#311](https://github.com/MehdiMamas/agent-sync/issues/311)).
- **Claude Code's own marketplace for plugins**, instead of our own installer ([#292](https://github.com/MehdiMamas/agent-sync/issues/292), phase 2).
- **A real Linux desktop.** CI builds and tests it, but nobody has told us how it runs ([#210](https://github.com/MehdiMamas/agent-sync/issues/210)).
- **Feeding random bytes to the code that reads other people's files** ([#310](https://github.com/MehdiMamas/agent-sync/issues/310)).
- **Following a public setup by link**, read-only ([#194](https://github.com/MehdiMamas/agent-sync/issues/194)).
- **A code-signed Windows installer.** It costs money every year, so Windows still shows a warning.
- **End-to-end encryption.** GitHub can read what is in your private repo.

Tried one of these? Tell us what happened in its issue, even if it failed. That belongs on this page too.
