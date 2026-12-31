# Building from source

You need Rust (stable), Node 22 or later, and pnpm.

```
pnpm -C app/ui install
pnpm -C app install
pnpm -C app tauri dev
```

The layout:

- `crates/engine` (pure rules), `crates/github`, `crates/store`, `crates/fs`, `crates/actions`: the sync engine in layers; `crates/cli`: the command line. See [architecture.md](architecture.md) §2.
- `app/src-tauri`: the desktop app (Tauri 2): tray, background sync, commands for the window.
- `app/ui`: the app's window (React, TypeScript and Vite).
- `relay/`: the web service for updates and feedback ([relay/README.md](../relay/README.md)).

`pnpm -C app/ui dev` serves the window in a browser with a fake backend (`?signedOut`, `?empty` and `?noHistory` show other states).

Sign-in needs a GitHub OAuth app with device flow turned on: set `CLAUDE_SYNC_GITHUB_CLIENT_ID` when you build. Updates and feedback need `CLAUDE_SYNC_RELAY_URL`. A release build (`pnpm -C app tauri build`) signs its update bundles, so it also needs `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

The design is in [architecture.md](architecture.md) and releases are described in [releasing.md](releasing.md). To contribute, see [CONTRIBUTING.md](../CONTRIBUTING.md). To report a security problem, see [SECURITY.md](../SECURITY.md).
