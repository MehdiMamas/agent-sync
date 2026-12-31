<p align="center">
  <img src="docs/images/icon.png" width="96" height="96" alt="Agent Sync logo">
</p>

<h1 align="center">Agent Sync</h1>

<p align="center">
  Your Claude Code setup, the same on every computer you use.<br>
  Then, if you want, share parts of it with friends.
</p>

<p align="center">
  <a href="https://github.com/MehdiMamas/agent-sync/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MehdiMamas/agent-sync/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="https://github.com/MehdiMamas/agent-sync/releases/latest"><img src="https://img.shields.io/github/v/release/MehdiMamas/agent-sync" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/MehdiMamas/agent-sync" alt="License: MIT"></a>
  <a href="https://github.com/MehdiMamas/agent-sync/releases"><img src="https://img.shields.io/github/downloads/MehdiMamas/agent-sync/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux%20(beta)-blue" alt="Platforms: Windows, macOS, Linux (beta)">
  <a href="https://scorecard.dev/viewer/?uri=github.com/MehdiMamas/agent-sync"><img src="https://api.scorecard.dev/projects/github.com/MehdiMamas/agent-sync/badge" alt="OpenSSF Scorecard"></a>
  <a href="https://www.bestpractices.dev/projects/17254"><img src="https://www.bestpractices.dev/projects/17254/badge" alt="OpenSSF Best Practices"></a>
  <a href="https://codecov.io/gh/MehdiMamas/agent-sync"><img src="https://codecov.io/gh/MehdiMamas/agent-sync/graph/badge.svg" alt="codecov"></a>
  <a href="https://github.com/MehdiMamas/agent-sync/actions/workflows/reuse.yml"><img src="https://github.com/MehdiMamas/agent-sync/actions/workflows/reuse.yml/badge.svg" alt="REUSE"></a>
</p>

Agent Sync is a small app that sits in your tray. It keeps your Claude Code setup in a **private GitHub repo you own** and brings it to your other computers. There is no Agent Sync account, and no server of ours holds your files.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/personal-dark.png">
    <img src="docs/images/personal-light.png" width="440" alt="The Personal tab in Settings: personal memory is on, and you choose what syncs">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/group-dark.png">
    <img src="docs/images/group-light.png" width="440" alt="A group's Review tab: a friend's change to CLAUDE.md, with buttons to accept it, choose lines or decline it">
  </picture>
</p>

(The people and groups in the screenshots are made up.)

## What it does

**For you, on all your computers**

- Syncs your own `CLAUDE.md`, Claude's memories, your settings and plugin state.
- A new computer signed in to the same GitHub account joins by itself. You can turn that off, or choose what syncs.
- Works on servers and WSL too, with a command line and no display.

**With friends, if you want**

- A group shares `CLAUDE.md` instructions, settings, skills, agents, commands and plugins through one private repo.
- Changes to the shared `CLAUDE.md` apply by themselves. Pick **Review first** in a group to see each change and accept or decline it. Declining only affects you.
- Before anything is shared, the app checks it for passwords and keys and refuses if it finds one.

Not there yet: your personal skills, agents and commands don't sync between your computers, and only Claude Code is supported. [What we tried](docs/what-we-tried.md) has the full picture.

## Install

Get the latest version from the [Releases page](https://github.com/MehdiMamas/agent-sync/releases/latest). The files are still called `claude-sync`, the app's old name.

| System | File | Good to know |
| --- | --- | --- |
| Windows | `..._windows_x86_64-setup.exe` | Not code-signed, so Windows may warn you: click **More info**, then **Run anyway** |
| macOS | `..._darwin_universal.dmg` | Signed and notarized by Apple |
| Linux (beta) | `.deb` or `.AppImage` | Built and tested by CI, but [nobody has reported trying it on a real desktop yet](https://github.com/MehdiMamas/agent-sync/issues/210) |
| Server or WSL | [one command](docs/guide.md#servers-and-wsl) | No display needed |

The app updates itself after that.

## Start

1. Open Agent Sync, click **Sign in with GitHub** and enter the code it shows.
2. Go to **Settings → Personal** and turn on **Personal memory**. The first time, it makes a private repo on your account.
3. Install and sign in on your other computer. It picks up your setup.

To share with friends, click **New group**, then invite them by GitHub login on its **Members** tab. The [guide](docs/guide.md) covers groups, reviews, conflicts and the command line.

> **Only join groups you trust.** A group can share plugins, hooks and settings, and those can run code on your computer.

## Learn more

- [Guide](docs/guide.md): everything the app does and how to use it
- [Privacy and access](docs/privacy.md): what it can see, where things are stored, what is public
- [What we tried](docs/what-we-tried.md): the idea, what worked, what didn't, what is left
- [Architecture](docs/architecture.md) and [building from source](docs/building.md)
- [Report a security problem](SECURITY.md) privately

## Help out

Pick a [good first issue](https://github.com/MehdiMamas/agent-sync/labels/good%20first%20issue) or something marked [help wanted](https://github.com/MehdiMamas/agent-sync/labels/help%20wanted). Each one says what "done" means, so you can hand it to your own Claude or Codex. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

## License

MIT. See [LICENSE](LICENSE).
