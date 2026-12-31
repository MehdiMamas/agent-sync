# Contributing

Thanks for helping. Issues and pull requests are welcome. For a big change, open an issue first so we can agree on the approach.

- Questions and ideas: [Discussions](https://github.com/MehdiMamas/agent-sync/discussions).
- Bugs and concrete requests: [Issues](https://github.com/MehdiMamas/agent-sync/issues). The ones labelled [good first issue](https://github.com/MehdiMamas/agent-sync/labels/good%20first%20issue) are small and self-contained; [help wanted](https://github.com/MehdiMamas/agent-sync/labels/help%20wanted) ones need more time or a platform you have.
- Security problems: privately, see [SECURITY.md](SECURITY.md). Never in a public issue.
- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Set up

You need Rust (stable), Node 22 or later, and pnpm. [Building from source](docs/building.md) shows how to run the app. The design is in [docs/architecture.md](docs/architecture.md); keep it in step with your change.

## Working with an agent

You can hand an issue to your own Claude or Codex. Point it at the issue, `AGENTS.md` and [What we tried](docs/what-we-tried.md), and tell it to stop when the issue's "Done when" list is met. Read the result yourself before you open the pull request: you are its author.

The app's design is being reworked in [#300](https://github.com/MehdiMamas/agent-sync/issues/300). Until that is settled, please don't change how screens look or are laid out.

## Checks

New functionality must come with automated tests in the test suite, and a bug fix comes with a test that fails before the fix.

Run every check before you open a pull request:

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1   # Windows
scripts/check.sh                                                        # macOS, Linux, Git Bash
```

They run `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, the relay's tests and typecheck, and the UI tests and build. They print a summary and exit non-zero if anything failed.

To run one part on its own:

```
cargo test --workspace
pnpm -C relay test
pnpm -C relay typecheck
pnpm -C app/ui test     # the UI's unit tests (activity feed parsing)
pnpm -C app/ui build
```

## Pull requests

- Keep one change per pull request.
- In the description, paste the commands you ran with their exit codes and test counts, and name the operating system.
- Never commit tokens or keys. The app's secret scan patterns are in `crates/engine/src/secrets.rs`.

To be listed as a contributor, comment `@all-contributors please add @<your-login> for <contribution type>` on your issue or pull request (types: `code`, `doc`, `test`, `bug`, `ideas`, `platform`, `translation`).

By contributing you agree that your work is licensed under the [MIT License](LICENSE).
