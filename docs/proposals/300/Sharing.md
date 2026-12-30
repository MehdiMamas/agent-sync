# Keep personal instructions when sharing an excerpt

[Technical proposal](Proposal.md) · [Design walkthrough](Design.md) · [Issue #300](https://github.com/MehdiMamas/agent-sync/issues/300)

Section 42 traces the source at [a125fe7](https://github.com/MehdiMamas/agent-sync/commit/a125fe7448b206c902c275a95f429d5f7be6ac90). [Section 43](#43-share-once-keep-both-computers-whole) describes a proposed test with fictional data. No live sync was performed.

## 42. Does sharing remove personal lines?

**Sharing review    /    Evidence**

The docs say yes. At a125fe7448b2 the Rust share command appends the personal body to the group file. I found no evidence that this command cuts the shared lines from the original.

### Documented behavior

README line 92 describes removing shared instructions at creation. Architecture §4, lines 84–93, explicitly says removal defaults on after the group applies, with a backup, and that personal sync can carry the shorter text to devices that have yet to join.

### What the pinned source shows

The creation form takes a name and displays the owner. The create action writes group metadata. ShareClaudeMd takes only a repo. In edits.rs lines 360–391, the action reads CLAUDE.md and strip excludes the managed block and group imports. It appends the remaining body under the login, then scans and pushes or proposes it. The remove call takes an entry from an in-memory map of remote files.

The test in actions.rs lines 1913–1920 checks only the outgoing blob. I found ShareClaudeMd in the generated command type, with no caller in the handwritten desktop UI. Share on the edits screen submits a change to an existing group copy. Copy between groups also starts with group content. Neither selects personal lines.

### What could reach a second computer

CLI join separately backs up, requests a first sync and strips matching pasted runs outside the managed block. Suppose both devices sync personal CLAUDE.md. If A’s file is shortened, the remote matches A’s base and A uploads the edit, an unchanged B can pull the shorter text. B has no group import to replace it. This follows from the sync logic. I did not reproduce a loss.

> **Tradeoff**
>
> Use two controls for the page 43 test. Move X out and sync the shorter file, and B loses X. Copy X and import it verbatim, and A reads X twice. Keeping a private link to the copied passage costs extra tracking but lets A suppress only its own duplicate.

**Sources**

[Architecture §4 L84–93](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L84-L93) · [README L92](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L92-L92) · [GroupsForms](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/GroupsForms.tsx#L15-L65) · [New group](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/groups.rs#L117-L132) · [Share command](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/model.rs#L486-L501) · [Dispatch](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/core.rs#L383-L389) · [Append path](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/edits.rs#L360-L391) · [Scan and send](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/edits.rs#L225-L272) · [Append assertion](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/tests/actions.rs#L1913-L1920) · [Group edit UI](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/GroupEdits.tsx#L84-L113) · [Edit source](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/edits.rs#L72-L80) · [Group copy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/copy.rs#L68-L105) · [CLI join](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/run.rs#L343-L382) · [Pasted text](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/adopt.rs#L29-L111) · [Strip and compose](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/claude_md.rs#L47-L89) · [Disk adapter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L324-L375) · [Personal pass](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L391-L407) · [Planner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L100-L188) · [Local edit](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L192-L229)

## 43. Share once, keep both computers whole

**Sharing review    /    Proposed test**

Synthetic acceptance fixture for the proposed behavior. A and B use the same personal account. Only Windows A uses a sample group as a member. Mac B stays personal-only, even if GitHub access is account-wide.

| Fixture step | Windows A   /   CRLF | Mac B   /   LF |
| --- | --- | --- |
| 1. Verify baseline | Each CLAUDE.md contains P “Use short headings.” and X “Cite test results.” Save raw files and settings before any write. | Same P and X. A local permissions.additionalDirectories entry points to /demo/Garden. Record its exact bytes. |
| 2. Share only X | A previews, scans and proposes a copy of X. The host merges only X. A approves the local import. Personal P and X remain. Expand imports and count each exactly once. | Run personal sync. Compare the full file and local setting byte for byte. No group enrollment, content fetch, import, settings change or execution. |
| 3. Review a change | The group adds G “Attach a diagram.” A accepts G and declines a rewrite of X. After two passes and restart, effective counts are P × 1, X × 1, G × 1. | No G or rejected rewrite in B’s file or personal export. The group never receives P, local paths, neighboring lines or private tracking data. |
| 4. Leave with an edit | After leave preview, edit X to “Cite dated results.” Hold personal publication. Reject the stale leave plan, reread, back up and reconfirm. Remove only the group import and G. Keep P and edited X once each. | B retains original P and X and its setting. A’s edit stays pending until separately approved. Repeating leave and sync changes nothing. |

### How the copy stays independent

Record the source occurrence, context and digest plus group ID, revision and copied block privately. Import only a derived local group view. Omit the linked, identical X there. Never deduplicate unrelated matching prose. An ambiguous or changed match holds the group hunk for review. Leaving must preserve today’s personal text, never restore a stale snapshot over it.

> **Two different duplicate checks**
>
> Closed #286 covered duplicate delivery by the script and app engine. Retain one writer per group per device, including after restart. Separately count effective instructions across personal text and imports. One writer can still load two copies.

**Sources**

[Strip and compose](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/claude_md.rs#L47-L89) · [Block rewrite](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/text.rs#L55-L95) · [Group imports](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/apply.rs#L86-L120) · [Settings filter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L55-L128) · [Leave](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/groups.rs#L305-L338) · [#286](https://github.com/MehdiMamas/agent-sync/issues/286) · [Runner recovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L518-L618) · [Group guard](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/groups.rs#L344-L351) · [Handoff test](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/core.rs#L1037-L1068)
