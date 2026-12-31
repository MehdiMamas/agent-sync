# Agent Sync · A personal-first design and implementation proposal

**Proposal for [#300](https://github.com/MehdiMamas/agent-sync/issues/300)** · [v2.2.6](https://github.com/MehdiMamas/agent-sync/commit/a125fe7448b206c902c275a95f429d5f7be6ac90) · 30 December 2026

Design and implementation proposal only. Read the [design walkthrough](Design.md) or jump to the [sharing evidence and acceptance test](Sharing.md). Section numbers match the [technical PDF](Agent-Sync-Proposal.pdf).

## 03. A personal setup that travels

**Decision**

Approve a personal-first direction and a bounded technical trial. Make every later rollout conditional on proof that it preserves files and consent.

> **On the second computer**
>
> Mira signs in with the same GitHub account. She checks the destination, reviews six additions and leaves one differing instruction file alone. Neither joining a group nor opening a terminal is part of setup.

### Decisions that can be made independently

| Area | Vote | Recommendation |
| --- | --- | --- |
| Start screen | Take | Lead with My setup and Computers. Keep Groups one click away. Show pending work per computer. |
| Current stack | Keep | Retain the Rust engine, SQLite, Tauri, React, CLI, private GitHub storage and signed updates. |
| Delivery | Blend | One app planner for both scopes. Stop the scheduled script only after a verified handoff. Treat marketplace installs as a gated provider. |
| Review | Take | Preview first imports, changes and deletes. Keep both sides of conflicts. Execution authority stays on each computer. |
| Personal writes | Blend | Trial one small batch that GitHub rejects if the branch has changed. Keep the transport replaceable. |
| Codex | Take later | Pilot personal global instructions, one typed setting and text skills after the Claude path passes safety gates. |

### The cost to accept up front

A review step adds friction. A second computer gets a clean comparison instead of an automatic first write. Existing users keep their sign-in, membership and files. Some sensitive actions will need confirmation again. The first three proposed PRs total 5–9 engineering days. Review the larger estimates on page 30 before proceeding.

**Sources**

[Issue #300](https://github.com/MehdiMamas/agent-sync/issues/300) · [Blueprint #224](https://github.com/MehdiMamas/agent-sync/issues/224) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32)

## 04. What a newcomer sees today

**Product audit**

The browser mock demonstrates the navigation and copy. It cannot establish what an actual sign-in, disk write or remote sync does.

| Moment | Observed or documented today | Proposed change |
| --- | --- | --- |
| First run | A Claude sharing pitch leads to GitHub. After the fake code and Continue, the user lands in Groups. Empty state repeats New and Join. | Show the private destination first. Return from the browser directly to save, compare or skip. Remove duplicated group calls to action. |
| Computer two | Personal memory is under Settings. The page mentions rules and skills, and device controls sit further down. The user must infer direction. | Show each source and destination, exact additions, matches and held differences. Put computer management on its own page. |
| Joining | An invitation and a generic trust warning ask for a broad decision. Repository access and local effects are hard to distinguish. | Accept access first if necessary. Then show an inert inventory. “Keep access only” is a useful end state. |
| Review | Follow group can coexist with pending changes. Declining sample lines works, but first import and inherited policy are unclear. | Show first import, exact result and removals. Separate ordinary text from settings, plugins and jobs. |
| Problems | After the group wins, a saved copy offers Open, Share mine or Delete. Clashes and local edits have other paths. A retry banner cannot explain them all. | Group decisions under Review, routine events under History. State what stopped, what remains safe and the next action. |
| Appearance | Both themes retain the same labels and hierarchy. Multiple rows and controls compete at small sizes. | Retain both themes. Put the decision and its destination ahead of counts and decoration. Collapse the rail at small widths. |

**Sources**

[App.tsx](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/App.tsx#L73-L100) · [Settings UI](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/Settings.tsx#L256-L340) · [Device removal UI](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/Settings.tsx#L171-L211) · [GroupsForms](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/GroupsForms.tsx#L15-L65) · [Setup instructions](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L90-L109) · [Screenshot tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/e2e/screens.spec.ts) · [Conflicts UI](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/Settings.tsx#L900-L955)

## 05. Keep the window, change the journey

**Design choices**

The app can feel familiar to current members while making a second computer the easiest path for a new owner.

### Where the earlier plans help

The #224 blueprint is a useful record of flows, edge cases and visual tests. Keep the stable rail, compact window and parity checklist. Move Groups out of the landing route, replace the personal-memory switch with an inventory and separate a preview from applying it. Revise named screenshots only after the flows are chosen.

| Option | Benefit and cost | Risk and migration |
| --- | --- | --- |
| Reorder current screens | Smallest change. A shortcut to Settings costs about 2–4 engineering days. | Fast to ship, but the old scope, automatic first join and missing comparison remain. Preserve as a temporary deep link only. |
| Personal home and Review | Recommended. About 7–12 days for flow design and two test rounds, plus the engineering slices later in this report. | One more decision at setup. Old Groups, review and Settings links still work. Existing group-only users can skip setup permanently and resume their last group. |
| Setup wizard every time | Strong instruction for novices. A separate wizard and dashboard add duplicate navigation and test states. | Repeated onboarding interrupts members. Use a resumable, first-use sequence only. Never reset it after a routine update. |

### Quiet still matters

Keep #292 phase 1. Record routine syncs, harmless retries and installed updates without interruption. An optional new offer can wait in Review. A real conflict, unsafe transfer or unrecoverable sign-in gets one persistent action. Deduplicate by scope, item and failure class. Clear it only when fixed.

**Sources**

[Blueprint #224](https://github.com/MehdiMamas/agent-sync/issues/224) · [v2 design](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-DesignDirection.dc.html) · [v2 personal flow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-FlowPersonal.dc.html) · [v2 group flow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-FlowGroup.dc.html) · [v2 parity](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-Parity.dc.html) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292)

## 06. Define “up to date” narrowly

**Design contract**

Success means this computer’s selected items match a verified version and there is no outstanding decision, upload or failed operation for them.

| State on Travel | What the owner sees | What the app must do |
| --- | --- | --- |
| Nothing selected | “Choose what syncs” or “Set up later” | No implicit upload, repository creation or empty destination files. |
| Saving | “2 edits waiting” and the next attempt | Show elapsed time and a manual check. Keep edits on disk. Serialize attempts. |
| Offline or limited | Last good check and retry time in History | Back off quietly. Offline cannot mean signed out. A fresh remote comparison must precede delivery. |
| Needs review | “6 added, 1 differs” with Compare | Leave both originals untouched. Keep independent items moving. Reopen the same decision after restart. |
| Action required | Reason, affected scope and safe repair | Stop on unknown privacy, loss of access or unsafe content. Do not clean up user files on an ambiguous response. |
| Current here | “Travel checked 7 items at 10:42” | Verify the remote receipt and local state. Show Desk’s last contact separately. Never claim every computer is current. |

### Fewer surprises at the edges

Show a separate last-upload time. A dirty computer can close the window and continue in the tray. A real quit makes a bounded attempt and persists unfinished work. Pause here, stop syncing everywhere and remove a listing are different actions. None erases Git history or revokes a GitHub session.

> **Timing proposal**
>
> Keep the current hourly routine cap for legacy sync. After transport gates pass, offer a one-minute quiet period for changed selections and a five-minute flush target while online. Coalesce bursts and obey rate limits. Manual sync remains available.

**Sources**

[Sync totals](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L104-L180) · [Routine hold](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L101-L111) · [Personal timing](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L21-L29) · [After pass](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L518-L578) · [Device records](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L580-L631) · [Personal Off](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L331-L355) · [Notice rules](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/src/bases.rs#L142-L166)

## 07. What the four alternatives teach

**Comparisons**

The useful distinction is who can cause a change on the receiving computer. These are source comparisons at specific revisions, with no competitor software installed.

| Project and revision | Useful mechanism | Decision for Agent Sync |
| --- | --- | --- |
| Skillshare  a517f1a9 | A previewable sync, managed inventory and multiple deployment modes make it easier to understand what belongs to the tool. | Borrow the dry run and manifest. Use inspected copies for personal folders. Shared live links could change an accepted file outside review. |
| Skills Manager  28c9f62e | Snapshot and restore, skill-level selection and separation of library sync from deployment. | Show a dated recovery point and a destination-specific apply step. Keep a single home for multiple categories instead of asking users to manage another library. |
| Claude Brain  09242f05 | Session-start and session-end hooks plus an agent for reasoning about merged content put continuity first. | Keep continuity as an outcome. Use deterministic comparison and an editable result. Do not install lifecycle hooks, expose notes to a model or silently rewrite memory. |
| Claude Nomad  db58300a | Explicit filters, portability diagnostics and an option to carry more session context. | Offer a local readiness check with reasons for exclusions. Leave transcripts, generated state, credentials and live links outside the transfer set. |

### Where to differentiate

Show the exact effective result before a change, name who can see it and make a mistaken choice reversible on one device. A large catalog of tools can wait. One reliable personal handoff is a stronger first milestone than four partially compatible importers.

**Sources**

[Skillshare](https://github.com/runkids/skillshare/blob/a517f1a9d5f77124e0eb30bf5629db4da4738fe6/README.md) · [Skillshare source](https://github.com/runkids/skillshare/blob/a517f1a9d5f77124e0eb30bf5629db4da4738fe6/internal/sync/sync.go#L369-L404) · [Skills Manager](https://github.com/xingkongliang/skills-manager/blob/28c9f62effb865aeb22849f6d199db50769eb0c8/README.md) · [Skills Manager source](https://github.com/xingkongliang/skills-manager/blob/28c9f62effb865aeb22849f6d199db50769eb0c8/src-tauri/src/commands/sync.rs#L14-L82) · [Claude Brain](https://github.com/toroleapinc/claude-brain/blob/09242f058e11fb1f8450c54dc3ceed251c87842c/README.md) · [Claude Brain source](https://github.com/toroleapinc/claude-brain/blob/09242f058e11fb1f8450c54dc3ceed251c87842c/hooks/hooks.json#L3-L22) · [Merge agent](https://github.com/toroleapinc/claude-brain/blob/09242f058e11fb1f8450c54dc3ceed251c87842c/agents/brain-merge.md#L11-L30) · [Claude Nomad](https://github.com/funkadelic/claude-nomad/blob/db58300af48eda614fc521a8114e4dff9a64e57e/README.md) · [Claude Nomad source](https://github.com/funkadelic/claude-nomad/blob/db58300af48eda614fc521a8114e4dff9a64e57e/src/core/config.ts#L218-L245)

## 08. Keep the six-crate core

**Architecture audit**

This is already a second-generation implementation. Moving to another language or rebuilding the desktop would put working platform behavior at risk before improving a single handoff.

| Boundary | What works now | Change in place |
| --- | --- | --- |
| engine | Pure plan, merge, formats, path rules, scanner and review. Traits isolate time, remote, storage and disk. | Produce a typed, inert change list with ownership, disposition and required consent. Keep parsing and policy deterministic. |
| github | One API client, conditional reads, known blobs, rate accounting and credential support. | Preserve typed authorization and stale-head failures across the Remote boundary. Add one bounded batch path for personal writes. |
| store | SQLite in WAL mode, versioned migrations, base snapshots, choices, request counts and v1 import. | Add private decision records and operation receipts. Never treat a corrupt or newer snapshot as an empty base. |
| fs | Platform paths, file checks, atomic writes, lock, crash hooks, group apply and personal pass. | Separate planning from activation. Capture raw preimages and directory ownership. Revalidate against real files just before mutation. |
| actions | A serialized Core and actor give both clients the same actions and snapshots. | Move checks made around the pass into explicit stages. Require a valid result for each later side effect. Return per-scope totals. |
| cli | Headless commands, service and updater reuse the shared stack. | Drive exactly the same previews, approvals and recovery. A noninteractive run can hold work without approving it. |

### Why keep these seams

A desktop-only sync engine would duplicate safety rules on servers. A separate daemon and RPC layer would add another credential boundary and upgrade protocol. Keep the actor and cross-process lock. Move responsibilities before adding a new crate.

**Sources**

[AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Engine traits](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/traits.rs) · [Actor](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/actor.rs) · [Store](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/src/lib.rs#L36-L110) · [Plan and apply](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L172-L248) · [Sync entry](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L22-L54) · [Pass order](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L435-L518)

## 09. Where the contract drifts

**Architecture audit**

Use the pinned implementation to set expectations. Fix misleading copy even if the wider redesign is deferred.

| Promise | What the code supports | Consequence for review |
| --- | --- | --- |
| Personal files | Settings mentions rules and skills. The personal pass classifies CLAUDE.md, memory, state and settings. Devices and machines are metadata. | Show actual supported categories. Skills, agents and commands need new personal mappings. Plugin state is not a reinstallable plugin. |
| Repo and switch | The README names claude-sync-personal and describes turning off one computer. New repos use agent-sync-personal. Off publishes a final account-wide choice. | Preserve both names. Explain whether stopping elsewhere is pending or confirmed. A local pause must never call the current account-wide Off action. |
| Remove a device | The device list is edited. A still-active device missing from the list can add its record again. | Distinguish forgetting a row, stopping enrollment, SSH trust removal and revoking GitHub access. |
| Group creation | The guide describes offering the owner’s instructions at creation. The form and create action set up group metadata. Sharing is separate. | Keep creation empty. Offer a blank draft. Page 42 distinguishes the documented move, the Rust append action and separate CLI cleanup. |
| Host control | The README suggests read-only members. A collaborator request can fall back after a 422. Personal-account private collaborators can have write access. | Show actual access and branch protections. Application roles cannot prove who authored a commit or prevent direct GitHub writes. |
| Instructions | The README suggests review first. The gate can follow automatic acceptance, takes first sight as accepted and treats intervening commits as one newest-author step. | Review the first version and net change. Never grant a bypass based on the latest author. Mark mixed or unknown authorship honestly. |

**Sources**

[Setup instructions](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L90-L109) · [Settings UI](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/screens/Settings.tsx#L256-L340) · [Four kinds](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L112-L130) · [Personal format](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/personal.rs#L8-L45) · [Personal Off](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L331-L355) · [Device records](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L580-L631) · [Create group](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/groups.rs#L102-L145) · [Collaborator request](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/api.rs#L389-L402) · [GitHub permissions](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/repository-access-and-collaboration/permission-levels-for-a-personal-account-repository) · [Review gate](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/review.rs#L49-L130) · [Architecture §7a](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L208-L237)

## 10. Where reliability needs evidence

**Architecture audit**

Small differences between the written architecture and the running path matter when two computers disagree.

| Area | Evidence at this revision | Decision |
| --- | --- | --- |
| Pass and summary | The action waits 10 seconds for a busy pass. Its success event sums group writes, removals and failures. Personal work is recorded separately. | Do not promise the longer wait in §6 or report “nothing changed” from group counts. Distinguish busy, deferred, partial and current. |
| Ownership | Ranked group settings and the managed instructions block run before personal sync. The personal settings view prunes machine-specific data. Its write overlays top-level keys. | This does not demonstrate the per-pointer separation a reader might expect. Prove that a rendered group preference cannot re-enter personal data or erase a local sibling. |
| Divergence | For ordinary concurrent edits with remote bytes, the planner can install the remote and save a local copy. Memory index and choices have special handling. | The existing behavior helps recovery but still changes the working file. Hold divergent edits. Do not assume every state format has the special merges described in §16. |
| Backups | Executor backups depend on edits and use a logical Disk read. Deletions have their own path. Managed edits have additional backup helpers. | Unify the guarantee at the last physical write. Require an intact raw preimage or an explicit record of prior absence. |
| Updates and identity | The desktop reads a public update feed directly. The relay still serves legacy routes. The headless client supports a protected file store as well as keychain flows. | Correct the blanket relay and keychain descriptions. Preserve existing identities. Do not introduce a synced or logged credential. |

> **Notice policy**
>
> #292 reduced noise. The store still has an explicit list of actionable kinds. Test actual outcomes, including deduplication and recovery, instead of inferring behavior from the issue summary.

**Sources**

[Architecture §6](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L156-L188) · [Architecture §16](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L390-L449) · [README privacy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L124-L140) · [Disk adapter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L324-L375) · [Settings overlay](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L404-L432) · [Pass order](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L435-L518) · [Divergence](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L238-L300) · [Journal and push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/exec.rs#L139-L209) · [Sync totals](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L104-L180) · [Notice rules](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/src/bases.rs#L142-L166) · [Architecture §12–13](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L322-L373) · [Desktop updater](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/src-tauri/src/update.rs#L12-L133) · [Headless storage](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/secrets.rs#L132-L176)

## 11. One planner, separate destinations

**Target design**

The same application can own both deliveries without combining their data. A personal selection must never be usable as the payload of a group write.

Personal selection and group review stay separate. Each uses the same sequence of planning, validation, exact preview, consent, verified backup, local application and recorded confirmation.

### Define a plan that can expire

Each entry names the account, repository ID and ref, tool, origin, logical item, relative destination, operation, old and proposed digests, group if applicable, expected remote head and required approval. The UI receives a short-lived local plan ID. It cannot submit arbitrary filesystem paths to a writer.

### Split ownership before projection

Build the personal view from explicitly selected, locally owned sources. Build every group view from that group’s accepted artifacts alone. Keep group drafts in an isolated staging area. Only after review should the app compose an effective local file. Never rebuild an upload by scanning the composed output.

### Keep orchestration explicit

Coalesce timer, manual, login and reconnect events. The actor serializes choices. A shared lock covers all clients at apply time. Release it during user review, then reacquire and revalidate. Gate jobs, plugins, SSH and runner transitions by successful, current authorization for the affected scope. A failed or busy pass cannot authorize new work.

> **Tradeoff**
>
> More ownership and receipt records cost storage and tests. In exchange, desktop, CLI and future tools use one refusal policy. Remove duplicated pass side effects and the legacy runner bridge only after compatibility gates pass.

**Sources**

[Actor](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/actor.rs) · [Engine traits](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/traits.rs) · [Sync entry](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L22-L54) · [Plan and apply](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L172-L248) · [Pass order](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L435-L518) · [Architecture §24–27](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L580-L630) · [Schedule](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/schedule.rs)

## 12. Make “whole setup” specific

**Personal data**

Claude Code remains the first complete path. Every category has a portable unit and a separate rule for activating it on another computer.

| Category | Personal transfer unit | Receiving rule |
| --- | --- | --- |
| Instructions | The owner’s global CLAUDE.md text. Exclude managed blocks, group references and generated material. | Compare with existing personal text. Show every change and any local imports. Hold unresolved references or absolute paths. |
| Skills | A named, versioned folder with SKILL.md and enumerated, reviewed text resources. Treat it as one unit. | Reject partial folders, links, executable bits, hidden scripts and unsupported assets. Review front matter and the whole file list before activation. |
| Agents and commands | Selected user `agents/*.md` and `commands/*.md` as distinct items, including front matter. | Hold unknown tool grants, shell interpolation or environment dependencies. Check command and skill names together for slash-command collisions. Never run scripts. |
| Settings | Only validated portable preferences. Start with showTurnDuration and spinnerTipsEnabled as booleans. | Apply per key, preserving local and managed configuration. No environment, credentials, policy, server definitions or hooks in this channel. |
| Plugins | An optional, credential-free source, immutable version, capability summary and reviewed package digest. Keep only validated portable plugin preferences. | Show missing access or prerequisites. Recheck exact artifact and ask for installation here. Exclude cached binaries, directories, session state and automatic activation. |
| Project memories | Off initially. Select a project alias, map folders locally and choose exact text files. Show byte counts and content. | No transcripts, nested worktrees or guessed cross-platform matches. Edited memory is sensitive text. Require a new review of changed files before sending. |

> **Deliberate boundary**
>
> Retain existing output styles, packs, project associations and optional group capabilities. Unsupported private files stay in place with reasons. Offer no catchall folder sync. Scripted skills and arbitrary plugin internals need separate future decisions.

**Sources**

[Personal paths](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/paths.rs#L87-L136) · [Four kinds](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L112-L130) · [Scan roots](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L216-L275) · [Setting ownership](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L24-L40) · [Settings filter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L55-L128) · [Claude settings](https://code.claude.com/docs/en/settings) · [Setting names](https://code.claude.com/docs/en/settings-reference) · [Claude skills](https://code.claude.com/docs/en/skills) · [Claude agents](https://code.claude.com/docs/en/sub-agents) · [Personal format](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/personal.rs#L8-L45)

## 13. Give Codex a small, typed adapter

**Personal data**

Start with an off-by-default personal preview. Resolve the installed client’s supported roots locally. Do not translate Claude Code instructions or infer that its permissions carry over.

| Category | Proposed support | Hold or exclude |
| --- | --- | --- |
| Global guidance | Select one nonempty AGENTS.md under CODEX_HOME, normally ~/.codex. Mark it as instructions that can steer an agent. | An AGENTS.override.md can take priority. Show that conflict and leave the override alone. Exclude nested project instructions and fallback files. |
| Settings | Read only the top-level model_verbosity field in user config.toml. Allow low, medium or high for a compatible client and model. | Preserve comments, table order and other local values. Hold unsupported versions, parse errors, profiles, overrides and managed policy conflicts. No whole-file copy. |
| User skills | A single, ordinary UTF-8 SKILL.md under `$HOME/.agents/skills/<name>`. Require a safe name, valid description and reviewed text. | The skills root differs from CODEX_HOME. Exclude project, admin and system trees, extra metadata or files, dependencies, scripts, binaries and links. |
| Everything else | Keep private and local. Report only a category and a reason for ineligibility. | Never transfer auth.json, keychain data, OAuth or API credentials, chats, sessions, logs, history, personal memory, state databases, caches, hooks, MCP servers, trust, approvals, sandbox or network policy. |

### An example across operating systems

Travel selects model_verbosity = "low" and the outline skill. Resolve the receiving home locally, check tool support and render an exact before-and-after. A local override leaves instructions held. Neither a missing tool nor an unrecognized schema should create a root or trigger an install.

> **Growth gate**
>
> Add no Codex groups, plugin installs, jobs or custom agents in this pilot. Expand one typed field or artifact at a time with compatibility fixtures. Never invoke a model or sign in during discovery.

**Sources**

[Codex instructions](https://developers.openai.com/codex/guides/agents-md/) · [Codex skills](https://developers.openai.com/codex/skills/) · [Configuration](https://developers.openai.com/codex/config-basic/) · [Config reference](https://developers.openai.com/codex/config-reference/) · [Authentication](https://developers.openai.com/codex/auth/)

## 14. Preserve each origin inside one file

**Personal data**

Two tools may have similar features. Even inside one tool, a physical file can contain more than one owner’s content. Track ownership at the smallest safe unit.

### Three records, one effective setting

Use a stable key made of tool, category, logical name and origin. Keep the last accepted personal value, the current local value and each group’s requested value separately. Record the effective value and the writer that produced it. Re-read local bytes before editing. Preserve untouched fields, comments where supported, encoding and line endings.

| Synthetic step | Effective display preference | Personal export and recovery |
| --- | --- | --- |
| Initial state | Mira chose showTurnDuration = false on Desk. | Only the typed boolean false travels to Travel. Unknown local settings remain local. |
| Group suggests true | A separate comparison shows false and true. Mira chooses true on Travel only. | Keep the personal source false. Record the group overlay and its prior value. Never export true merely because it appears on disk. |
| Another group disagrees | Leave the current value alone. Show both group names and the personal default. | A rank may order the list. It cannot silently decide conflicting ownership. A user can leave one contribution unapplied. |
| Leave the group | Restore the previous value only if the live value is still the one the app wrote, with a backup and preview. | An intervening local edit becomes a conflict. Keep other owners and all unknown fields intact. No remote personal edit is inferred. |

### Files and folders need the same rule

Reserve each physical destination once after resolving case and Unicode equivalence. Treat a skill as a set. A managed reference in CLAUDE.md can point to an accepted, immutable group copy. Never let a fetched file overwrite that active copy before approval. Hold ambiguous origins for review. Pages 42–43 apply this to sharing personal instructions.

**Sources**

[Settings filter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L55-L128) · [Setting ownership](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L24-L40) · [Disk adapter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L324-L375) · [Settings overlay](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L404-L432) · [Architecture §8–9](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L261-L281) · [Managed edits](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/apply.rs#L72-L121) · [Settings apply](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/apply.rs#L234-L249) · [Pass order](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L435-L518) · [#174](https://github.com/MehdiMamas/agent-sync/issues/174) · [#175](https://github.com/MehdiMamas/agent-sync/issues/175)

## 15. Keep conflicts out of the working file

**Reliability**

Compare the last verified common version B, current local projection L and remote projection R. Absence is a value. An unreadable, missing or partial inventory is not a deletion.

| Comparison | Result | Safeguard |
| --- | --- | --- |
| L equals R | Already matches. Record agreement after validation. | Do not rewrite bytes for newline-only differences. Retain the target’s line-ending convention. |
| No base | Offer additions if one side is empty. If nonempty copies differ, compare first. | An empty first-use destination never votes to delete remote material. Unknown ownership stays on hold. |
| L equals B | Remote-only change. Stage the inbound result. | Apply only within current consent. Review changed instructions, code-bearing content and deletions again. |
| R equals B | Local-only change. Queue the selected personal item. | Scan the exact outgoing bytes. A group edit instead offers Keep local or a separate draft. No implicit group push. |
| Both changed | Keep both. Offer either version or an editable combination. | Show the actual final content. Only proven disjoint typed edits can merge automatically. A text merge is a suggested result. |
| Delete vs edit | Keep the surviving bytes and deletion intent in review. | Do not republish or remove silently. Explicitly confirm propagation, destination and backup. Treat renames as coupled moves. |

### Carry forward the useful special cases

Normalize textual CRLF for comparison, keep stable key order and preserve opaque unknown choice fields without treating them as permissions. A memory-index line union can suggest a draft, but should never resurrect a removed private fact unasked. Keep reviewed deletion records until enrolled devices acknowledge them. A stale, returning computer must compare.

> **Remember pending decisions**
>
> Persist its old common base and the new remote candidate separately. A newer unrelated commit may advance the observed head. It cannot make a declined or pending file appear accepted on a 304 response.

**Sources**

[Planner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L100-L188) · [Divergence](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L238-L300) · [Personal conflict](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L391-L432) · [Plan guards](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/plan_guards.rs) · [Memory test](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/memory_fixed_point.rs) · [#159](https://github.com/MehdiMamas/agent-sync/issues/159) · [#169](https://github.com/MehdiMamas/agent-sync/issues/169)

## 16. A concrete round trip

**Technical contract**

Use the same synthetic fixture in UI tests, engine properties, the GitHub mock and CLI output. This makes it possible to reject a misleading green success state in every client.

### Start with seven selected items

Desk has one instruction file, two text-only skills, one agent, one command and two portable settings. Travel already has different instructions. It also has an unselected local preference. Use a symbolic head H1 and a typed work list. The actual private repository and user names need never appear in a test report.

| Step | Proposed state transition | What must be observable |
| --- | --- | --- |
| Compare at H1 | Four new files, two setting keys, one conflicting CLAUDE.md. The settings keys share a physical file. | Seven logical items. Zero writes and zero group calls. Show every final relative path and both local and incoming text. |
| Approve six | Back up raw settings once. Stage four complete files and a two-key patch. Apply the exact reviewed contents. | Six items verified, one pending. Local-only settings survive unchanged. A new manifest must not include the unrelated key. |
| Decide later | Keep both instruction versions and the last common base. Persist the pending review and any local draft. | A 304 and a restart do not erase the pending item. History contains a restore point. No upload of Travel’s unapproved version. |
| Save a result | Desk has meanwhile published H2. The old confirmation no longer matches. Fetch the new candidate, preserve the draft and show the revised comparison. | No forced push. Reconfirm a changed item. A verified H3 result makes Travel current. Desk must compare before showing its own success. |

> **Useful negative test**
>
> After the merge, join a sample group and decline a proposed instruction. Its text must appear in neither the active managed copy nor the next personal export. A restore on Travel must pause that file without changing Desk. Also run the share-and-leave case on page 43.

**Sources**

[Personal paths](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/paths.rs#L87-L136) · [Planner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L100-L188) · [Divergence](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L238-L300) · [Journal and push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/exec.rs#L139-L209) · [Sync totals](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L104-L180) · [Action tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/tests/actions.rs)

## 17. Write only what can be recovered

**Reliability**

A rename is atomic for one file on supported systems. It cannot turn a filesystem, SQLite and a remote branch into a single transaction. Make the gaps explicit.

### Before the first mutation

Under the shared lock, recheck identity, destination containment, free space, current bytes, permissions, remote revision and decision expiry. Stage all members of a coupled change. Write an owner-only recovery record outside every synced root. It includes a unique operation ID, intended digests, prior absence or exact raw originals, metadata and a manifest. Flush and verify it before any write, replacement, move or delete. Failure means no mutation.

| Durable phase | Action | If interrupted |
| --- | --- | --- |
| Prepared | Record approved inputs, backups and targets. Create temporary files on the target filesystem with restricted access. | If untouched, abandon staged output. Otherwise reconcile per target. Never discard the only record because it is old. |
| Local applied | Recheck each identity. Replace atomically where possible, preserve permissions and verify output. Move removals to protected recovery storage. | If bytes match neither preimage nor intended result, preserve and hold. Roll back a partial unit only where the app’s write is still intact. |
| Remote pending | For approved outgoing changes, revalidate and publish against the expected parent. Keep the old base until success is known. | After a timeout, inspect the actual head and affected content. Recognize a completed write, replan a divergence or keep a retry pending. |
| Verified | Persist confirmed per-item bases, ownership, decisions and receipt together. Then retire the journal. | Resume cleanup idempotently. Restore itself takes a backup and starts paused for the selected path. |

> **Residual risk**
>
> External editors ignore the app lock. Use platform-safe replacement that retains the displaced original, with before-and-after verification. If this cannot be guaranteed, stage a separate copy and require manual reconciliation. Never garbage-collect unresolved originals.

**Sources**

[Journal and push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/exec.rs#L139-L209) · [Recovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/exec.rs#L99-L126) · [Atomic writes](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/atomic.rs#L14-L80) · [Managed edits](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/apply.rs#L72-L121) · [Settings apply](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/apply.rs#L234-L249) · [Store](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/src/lib.rs#L36-L110) · [Crash tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/tests/crash.rs) · [#197](https://github.com/MehdiMamas/agent-sync/issues/197)

## 18. Protect content at every boundary

**Safety**

Private repositories are access-controlled storage. GitHub, granted integrations and anyone with repository access may see their history. Never promise end-to-end encryption.

### Constrain who and what

Verify the expected GitHub identity, owner and repository ID, private visibility, authorized membership, branch, compatible marker and intended audience before reading content and again before sending. For personal data require owner control and no unexpected collaborators. If access cannot be verified, pause. A transfer, ambiguous redirect or unfamiliar marker requires a new decision. Check again after publication. A visibility change during a request remains a residual risk.

### Build an outgoing payload from scratch

Personal and group writers take different typed inputs. The group writer can only accept an approved group draft. Prohibit memory, state, backups, device records, private paths and credentials. Include only named files and fields. Reject unreviewed hidden files, malformed encodings and unknown schema versions. Do not embed the computer’s name in a commit message.

### Scan before any content leaves

Preserve the existing pattern checks. Disable content-supplied exceptions for this path. Inspect keys, decoded values, metadata, filenames and the final serialized changes across manual, automatic, copy, proposal and retry paths. Log only a rule ID and nonidentifying counts. Block the whole affected publication before the first blob, commit or attachment. Show a masked local location. Edit a copy, rescan and reconfirm. A clear scan cannot detect every sensitive fact.

> **Defensive review only**
>
> The current scanner recognizes an inline exception and the pre-pass distinguishes specific errors. Treat stricter checks as design requirements to verify, without assuming an incident. Keep sensitive findings private under the project’s security policy.

**Sources**

[Before pass](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L478-L515) · [Discovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L425-L466) · [Blob reuse](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L42-L73) · [Settings filter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L55-L128) · [Secret scanner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/secrets.rs#L1-L61) · [Planner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/plan.rs#L100-L188) · [Proposal branches](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/proposals.rs#L1-L75) · [GitHub permissions](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/repository-access-and-collaboration/permission-levels-for-a-personal-account-repository) · [Security policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/SECURITY.md) · [Log redaction](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/redact.rs)

## 19. Make previews safe to open

**Safety**

The receive side must be as selective as the sender. A private repository may contain accidental or malicious material. Validate the complete candidate before it becomes visible to a coding tool.

| Boundary | Proposed rule | Evidence to require |
| --- | --- | --- |
| Inventory | Read the tree first. Accept regular files of known modes under explicit roots. Bound entries, depth and total bytes before fetching. Refuse truncation. | Keep current personal limits of 256 KiB per file and 16 MiB total, plus the 1 MiB group plugin file limit. Add lower trial payload caps separately. |
| Destination | Validate every segment. Reject traversal, absolute paths, drive and network prefixes, ADS, reserved names, trailing dots, control characters and ambiguous normalization. | Test case-insensitive aliases, Unicode collisions, long native paths and directory-to-file changes on Windows, macOS and Linux. |
| Physical file | Reject links, junctions, reparse points, unsafe hard links and changes to any ancestor or root identity. Reopen through safe directory handles where supported. | Simulate a swapped parent during review, then an external save during replacement. Preserve both or refuse, including at a missing destination. |
| Display | Decode strict text only. Escape markup, terminal controls and invisible direction changes. No live links, images, shell interpolation or remote resources. Use a non-watched staging root. | Render exact bytes or a reversible escaped view. Truncation cannot count as full review. Mask flagged material and block activation. |
| Execution | Text may contain imports, tool grants or instructions to read local data. Parse supported front matter and dependency declarations. Hold unknown capabilities. | Review the entire package, including hidden behavior. Detection is imperfect. A clean scan is never permission to run. |

### Recovery material also needs protection

Limit access to the OS user, preserve appropriate permissions and never send backups to the repo or feedback service. Use space checks before capture and an explicit retention policy. Retain first-change and unresolved recovery points until the owner deliberately disposes of them.

**Sources**

[Path rules](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/paths.rs#L1-L52) · [Personal paths](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/paths.rs#L87-L136) · [Personal format](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/personal.rs#L8-L45) · [Plugin cap](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/group.rs#L1-L20) · [Plan and apply](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L172-L248) · [Atomic writes](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/atomic.rs#L14-L80) · [Blob reuse](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L42-L73) · [Claude Nomad source](https://github.com/funkadelic/claude-nomad/blob/db58300af48eda614fc521a8114e4dff9a64e57e/src/core/config.ts#L218-L245)

## 20. Keep the approval tied to the change

**Safety**

A private repository is not a trusted program. Even plain Markdown can change an agent’s behavior. No remote author, label or commit message grants local permission.

| Decision | What can happen | What cannot happen |
| --- | --- | --- |
| Join or create | Accept GitHub access explicitly, verify the private group and display its inventory. Create a new group with metadata alone. | No activation, scheduled task, environment change, plugin install, automatic seed or private file removal. |
| Use instructions | Show the last accepted result and full candidate. Approve or decline each addition, deletion or linked replacement. Persist a private decision. | No first-import shortcut. No host policy, newest author or matching display name bypasses approval. A decline cannot alter another member’s copy. |
| Use other data | Review each skill, agent, command, setting and proposed local destination. Explain ability to steer tools. Show effective values and changes to permissions. | No broad “accept all” across risk types. No local edit uploaded because it sits in a managed folder. A settings grant cannot enable a hook. |
| Propose or publish | Choose the destination first. Preview isolated text or a deliberate eligible copy. Verify role and branch protection. Use a member PR where authorized. Bind host review to the exact tip. | No direct member write through the app. If branch creation is unavailable, save an inert draft locally. Do not grant broader access to make the button work. |

### Make version drift visible

Key decisions by stable group identity, origin, path, accepted base, proposed bytes, local target and policy version. Recompute context when the head moves and require a fresh decision on affected differences. Preserve unaffected declines and surface uncertain attribution. Group-level approval of a PR does not mean local approval to apply it.

**Sources**

[Review gate](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/review.rs#L49-L130) · [Review rules](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/review.rs) · [Architecture §7a](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L208-L237) · [Join group](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/groups.rs#L182-L243) · [Proposal branches](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/proposals.rs#L1-L75) · [Collaborator request](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/api.rs#L389-L402) · [GitHub permissions](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/repository-access-and-collaboration/permission-levels-for-a-personal-account-repository) · [Synced choices](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/choices.rs#L1-L55) · [#119](https://github.com/MehdiMamas/agent-sync/issues/119) · [#127](https://github.com/MehdiMamas/agent-sync/issues/127)

## 21. Separate preference from execution

**Safety**

A user can prefer a group across devices without authorizing a command on a computer that has never inspected it. This is an explicit change to #119 and #127.

### Keep personal choices portable

Sync group order, membership intent, explicit off choices, review preferences and an optional “previously approved elsewhere” indication. Local grants live outside the personal repository. A carried acceptance is a suggestion on a new device. Make this a visible exception to the no-per-device policy. Deny or revoke wins while a decision is in doubt.

### A scheduled job needs its own grant

Retain the consent hash over schedule, prompt, working directory, mode, timeout and arguments. Bind it also to the group, job, local resolved folder, program identity, zone and effective permissions. Show the exact next run, command arguments, missed-run policy and stop control. Recheck at registration and immediately before dispatch. A stale OS task must be harmless.

### “Always allow” must be a separate choice

Default off. A second review may allow an expiring, per-group rule on this device for previously reviewed templates and bounded schedule changes. Name the folder, schedule window, tool, mode and maximum duration. New prompts, programs, targets or additional privileges always require fresh approval. A record of a matched rule belongs in History.

> **Stop means stop**
>
> On revocation, leave, account switch, unresolved authority or incompatible version, block dispatch before unregistering. Do not repeat a run with an unknown outcome. Report any running process separately. Hook registration is a separate executable decision. Unverifiable actions stay off.

**Sources**

[AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Synced choices](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/choices.rs#L1-L55) · [Job consent](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/jobs.rs#L228-L239) · [Job registration](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/jobs.rs#L443-L527) · [Job dispatch](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/jobs.rs#L600-L620) · [Architecture §17–18](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L458-L505) · [Job tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/tests/run_job.rs) · [#119](https://github.com/MehdiMamas/agent-sync/issues/119) · [#127](https://github.com/MehdiMamas/agent-sync/issues/127) · [#87](https://github.com/MehdiMamas/agent-sync/issues/87)

## 22. Use the native marketplace only if it passes

**Delivery**

#292 phase 2 would remove the app’s plugin implementation and allow background updates. Simplifying delivery is worthwhile. An unreviewed change to runnable content is a different risk from a signed app update.

### What exists

The app already calls Claude’s CLI for a bundled marketplace, checks for source changes, retries failures and leaves installations present on removal. The change in #295 matters for people without SSH keys. The upstream private-marketplace report #51806 was closed as a duplicate. Closure does not demonstrate reliable private installs in this configuration.

| Candidate | Benefit and cost | Required evidence |
| --- | --- | --- |
| Native marketplace | Less package management in Agent Sync. First spend 3–5 days on a bounded compatibility trial. | Clean Windows without SSH keys, macOS and Linux. Verify private access without exposing a token, immutable source selection, full pre-install inspection and a way to prevent unapproved updates. |
| Guarded existing adapter | Fallback if native fails. Retain the existing package plumbing behind the same approval interface. Costs more maintenance and disk space. | Verify every file and dependency at a pinned version. Stage in a non-active location. Install only the inspected bytes after a separate approval. Preserve the last known working version. |
| No safe provider | Keep the requested plugin in the inventory as unavailable. Lose convenience for this item. | Show missing prerequisites and a manual owner decision. Never retry through a second provider after uncertain success. |

### One provider per installed plugin

Record provider, source, revision, digest and installed state locally. Test inaccessible repositories, revoked access, modified sources, stale cache, offline restart, interruption and concurrent updates. Explain leftovers on leave. Offer a reviewed disable or uninstall, never remove an independently installed plugin. If provider policy mandates silent executable updates, keep that provider disabled.

**Sources**

[Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [Plugin actions](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/plugins.rs#L301-L351) · [Plugin lifecycle](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/plugins.rs#L432-L485) · [Plugin fingerprint](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/plugins.rs#L131-L150) · [Marketplaces](https://code.claude.com/docs/en/plugins/host-marketplace) · [Private install #51806](https://github.com/anthropics/claude-code/issues/51806) · [Linked #36655](https://github.com/anthropics/claude-code/issues/36655) · [PR #295](https://github.com/MehdiMamas/agent-sync/pull/295) · [#111](https://github.com/MehdiMamas/agent-sync/issues/111)

## 23. Retire the second writer safely

**Delivery**

The scheduled script is already responsible for one special group. Closed issue #286 records a past duplicate when app and script both delivered rules. The destination is one app-owned planner per scope and machine.

### Understand the existing handoff

The public adapter recognizes named group aliases, transition and full phases, a separate runner lock, a recent applied stamp, scheduler presence and a skills marker. A completion flag keeps the app’s group delivery off. This is evidence of state, not proof that every rule, hook and skill is equivalent. The private script was outside the review.

| Migration state | Permitted action | Failure behavior |
| --- | --- | --- |
| Discover | Disable new automatic handoffs in the bridge. Inventory per-device phase, actual schedules, locks, current files and effective settings. Preserve an existing single owner. | Unknown, stale, overlapping or transitional ownership blocks new writes. Label the current source and ask for a verified repair. |
| Compare only | Using an authorized fixture later, compute the app’s result without applying. Compare effective instructions, hook counts and order, plugin versions, skills and local edits. | An unexplained difference cannot pass. A new or changed executable action remains off until separately approved. |
| Quiesce | After a preview and consent, back up files and schedule definitions. Suppress legacy auto-healing. Disable future script starts and wait for running processes to exit. | The script need not honor the app lock. Verify both actual scheduler and process state. If uncertain, keep the app inactive. |
| Switch once | Write a durable owner record. Adopt matching files, remove only verified duplicate managed effects, then enable the app. Compare again after two ticks and a reboot. | Pause first. Restore verified preimages if unchanged. Re-enable the previous owner only with consent and proof the new one is stopped. |

> **Exit condition**
>
> Test every intermediate crash, repeated migrations and an older binary trying to restart the script. Do not delete the compatibility bridge until all supported installations have a recovery path.

**Sources**

[Runner markers](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L24-L39) · [Runner handoff](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L355-L445) · [Runner recovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L518-L618) · [Sync entry](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L22-L54) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [#286](https://github.com/MehdiMamas/agent-sync/issues/286) · [PR #289](https://github.com/MehdiMamas/agent-sync/pull/289) · [Handoff test](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/core.rs#L1037-L1068)

## 24. Fix the right part of #281

**Transport**

The write problem is real. The normal nonempty path already sends the planner’s map to a single push. It creates many blobs, one tree and one commit before advancing the branch.

**Modeled requests for a single push with 100 small changed text files**

Current REST 104 · Inline REST 4 · GraphQL trial 1. This excludes checks and retries.

### What is counted

For an initialized repository with N changed non-deleted files, count one base-tree lookup, N blob posts, one tree post, one commit post and one reference update. A deletion contributes a tree entry without a new blob. Head discovery, privacy checks, retries, verification and the separate device-list write are additional. Zero work should produce zero mutations.

### Handle initialization explicitly

A missing parent currently takes a different path with sequential Contents writes. Repository creation requests initialization, so verify that a neutral initial commit and target branch are ready. Never treat a permission error as an empty repository. A partial or absent marker must stop adoption. Do not seed personal files one by one.

### Keep the read fix separate

The #281 follow-up reports about 1,340 blob reads falling to 30 in one hour on one Mac after #284. The current reader reuses known bytes and a memo, including partial progress. Keep the conditional head check, local scan on a 304 and refusal of truncated trees. Filter entries by allowed path, mode and size before fetching content. Treat missing required blobs as incomplete.

> **Interpretation**
>
> The estimate of 104 calls covers the current upload path for 100 changed files. Actual hourly account usage depends on the workload. Measure total requests, bytes, retries and successful logical updates separately.

**Sources**

[Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [#281 follow-up](https://github.com/MehdiMamas/agent-sync/issues/281#issuecomment-7451336275) · [GitHub push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L75-L122) · [Journal and push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/exec.rs#L139-L209) · [Repo creation](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/api.rs#L307-L318) · [Device records](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L580-L631) · [Blob reuse](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L42-L73) · [PR #284](https://github.com/MehdiMamas/agent-sync/pull/284)

## 25. Ask GitHub to enforce the parent

**Transport**

Test GraphQL createCommitOnBranch for bounded personal writes. Its expectedHeadOid names the revision reviewed. This is the strongest reason to test it before changing transport everywhere.

| Option | Cost per eligible write | Decision and risk |
| --- | --- | --- |
| GraphQL commit | One mutation on an existing branch, with base64 additions and explicit deletions. 3–5 days to test with fixtures. | Preferred trial. Check capability, body size, GraphQL errors inside HTTP 200, point cost, branch rules and attribution. Use only for supported regular-file semantics. |
| Inline REST tree | Four calls with today’s base lookup. Send content per file in one tree, null SHA for a delete, then commit and non-force reference update. | Smaller change. A fast-forward requirement is weaker than an exact expected tip, especially after a rewind. Use only where an equivalent guard is proven. Never silently downgrade. |
| Local Git transport | A fetch and push can move packs without per-blob REST calls. More work for dependency, storage and authentication handling. | Reconsider for sustained large workloads. A separate mirror needs lifecycle management, credential isolation, no hooks or checkout, no forced update and a measured disk budget. |

### Bound the first trial

Propose a conservative local ceiling of 100 operations and 512 KiB encoded request size, subject to measurement. This is an app guard, not a GitHub limit. Keep a coupled unit together. If oversized, hold it or show genuinely independent batches with separate receipts and approval. Do not publish a partial folder or incomplete manifest.

### Handle uncertainty before retrying

Re-read an ambiguous response, compare the actual tip, parent and affected paths with the intended result, then acknowledge or replan. Reject stale approvals. Distinguish stale head, permissions, protection, validation and throttling. Do not treat every 409 or 422 as a race. A lost response never justifies an automatic fallback write.

**Sources**

[GraphQL commits](https://docs.github.com/en/graphql/reference/commits) · [Git file inputs](https://docs.github.com/en/graphql/reference/git) · [REST trees](https://docs.github.com/en/rest/git/trees) · [REST refs](https://docs.github.com/en/rest/git/refs) · [GitHub backoff](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [HTTP client](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/client.rs#L275-L370) · [GitHub push](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L75-L122)

## 26. Keep recovery quiet and measurable

**Authentication**

Preserve the same account, keychain identity and explicit logout. Distinguish an OAuth device poll from refreshing an expiring token before changing retry behavior.

### Keep what shipped

The desktop’s device flow requests repo and read:user. Explain that breadth and the intended destination. The sign-in recovery path checks the remembered account, respects deliberate sign-out and backs off. Never select another GitHub account just because it is available. Bind future recovery to a stable account ID. Offline startup is not proof of expiry.

### What the counter cannot tell us

Issue #281 reports 51,992 requests to the token endpoint. Pending device authorization and refresh both use it. The code already has a five-minute threshold and a guarded renewal path. Before attributing the count to a refresh loop, split local counters by reason, client class, response category and coarse elapsed time. Compare a normal hour and a restart cycle. Never capture bodies, headers, codes or identities.

| Condition | Response | Release test |
| --- | --- | --- |
| Pending login | One poller per attempt. Honor server interval, slow-down, cancellation and expiry. | Open two windows, cancel in one and verify polling stops without a saved code. |
| Due or refused | One renewal per credential store and account generation. Re-read after interprocess lock, persist the pair together and verify identity before reuse. | Parallel timer and manual sync cause at most one refresh for that generation. Avoid a blind retry of a write. |
| Offline or limited | Classify transport, 401, permission, primary quota and secondary throttle separately. Respect Retry-After or reset with bounded jitter. | Never trigger login on a transient failure. Do not discard a working stored identity or flood GitHub on restart. |

> **Zero credential exposure**
>
> Keep desktop tokens in the OS store. Preserve the isolated server credential file with owner-only permissions. Never place credentials in configuration, logs, synced content, crash text, diagnostic bundles, Git URLs or process arguments.

**Sources**

[Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [PR #293](https://github.com/MehdiMamas/agent-sync/pull/293) · [PR #253](https://github.com/MehdiMamas/agent-sync/pull/253) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [GitHub scopes](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/device.rs#L1-L14) · [OAuth grants](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/device.rs#L71-L166) · [Refresh policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/secrets.rs#L59-L91) · [HTTP client](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/client.rs#L275-L370) · [Recovery policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/signin.rs#L137-L259) · [Headless storage](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/secrets.rs#L132-L176) · [GitHub backoff](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api)

## 27. Give every client the same safety rules

**Product surfaces**

Keep Windows and macOS, Linux desktop support and a headless server path. Preserve automatic signed app updates. The relay has no role in transporting personal or group setups.

### Desktop and command line

React receives generated types and scope-specific status through the Tauri bridge. Keep file access, policy and mutating commands in Rust. Return only bounded inert previews on demand. Use the same command model from claude-sync-cli and the app’s CLI entry. Retain JSON output and exit codes 0 for success, 1 for failure and 2 for misuse.

A future preview command should return a versioned local plan ID, scope, counts, reasons and required approvals. Content is opt-in on a private interactive terminal. A separate confirmation must match that plan. Noninteractive sync can report pending work, never grant access. Include the join-time removal of pasted instructions in the preview. Preserve systemd or cron service installation, daemon lock and shared sync lock.

### Updates and feedback

The desktop checks public latest.json on start and a six-hour cadence. Keep signature verification, idle or quit installation and safe restart. Defer installation during a recovery operation. Preserve the CLI archive checksum plus signature and server-controlled update command. Test a bad signature, stalled download and restart with a journal present.

The relay supports older update and download routes, installation and explicit feedback. Feedback can open a public issue under the caller’s name and store attachments privately for triage. Keep it outside sync. Require a redacted preview, an explicit audience for each part and a cancellable queue bound to that account. Never attach previews, codes or raw file paths by default. A failed report cannot block sync.

> **Compatibility**
>
> Keep older commands, saved links and signed distribution identifiers. New screens may hide advanced options until asked. They must not remove SSH, packs, group management, history, proposals or headless administration.

**Sources**

[App.tsx](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/src/App.tsx#L73-L100) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [CLI contract](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/lib.rs#L1-L15) · [CLI dispatch](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/run.rs) · [CLI adoption](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/adopt.rs) · [CLI service](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/service.rs) · [Headless storage](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/secrets.rs#L132-L176) · [Desktop updater](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/src-tauri/src/update.rs#L12-L133) · [CLI updater](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/update.rs#L64-L99) · [Feedback client](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/feedback.rs) · [Report handling](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/api/feedback.ts) · [Legacy updates](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/api/update.ts) · [Relay overview](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/README.md) · [Daemon](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/src/daemon.rs#L130-L171)

## 28. Reuse the repository and isolate the format

**Migration**

A new top-level folder alone is insufficient. Older clients may fetch all blobs before filtering, and state/** already has broad local meaning. Isolate new material until every writer understands it.

### Recommended bridge

Keep the existing private repository ID and both legacy names. Introduce an explicitly versioned personal branch, for example setup-v1, behind an owner-approved compatibility check. Resolve this branch explicitly. Preserve the current main branch and its history. New personal repositories can start with a neutral initialization commit and no old auto-join marker.

Create a clean initial tree from an approved inventory, without copying the old tree. A new root or neutral seed avoids implicit legacy contents. Use a format marker, minimum reader and writer versions, tool, category, portable item ID, relative path, digest and optional tombstone. Resolve destination roots locally. No device-local executable grants or absolute paths in the manifest.

| Alternative | Benefit | Reason to defer |
| --- | --- | --- |
| Reuse main in place | One branch and familiar GitHub view. | Older writers can still change active data. A marker alone cannot revoke a running client. Existing paths also mix state and permissions. |
| New private repository | Straightforward isolation and rollback when an old repo has unexpected access. | Extra discovery and user decisions. Offer only as an explicit repair choice. Never create a second repo because a lookup timed out. |
| Versioned branch | Same owner and sign-in. No automatic legacy activation of new entries. | One more ref and a compatibility monitor. All branches share repository permissions. This is a format boundary, never a privacy boundary. |

> **What stays local**
>
> Use append-only SQLite migrations. Keep an owner-only database snapshot including WAL-consistent state, raw originals, open conflicts and old bases. Preserve unknown fields in the legacy source. Reject unsupported writers and newer schemas without mutation.

**Sources**

[Repository lookup](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L141-L190) · [Personal format](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/personal.rs#L8-L45) · [Discovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L425-L466) · [Before pass](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L478-L515) · [Blob reuse](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/remote.rs#L42-L73) · [Personal paths](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/paths.rs#L87-L136) · [Store](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/src/lib.rs#L36-L110) · [Architecture §24–27](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L580-L630) · [Personal On](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L279-L322) · [Import tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/tests/import.rs) · [#169](https://github.com/MehdiMamas/agent-sync/issues/169)

## 29. Move each installation exactly once

**Migration**

Preserve files, private repositories, groups and GitHub sign-in. The bridge must be able to stop halfway without activating two writers or treating absent data as a removal.

| Gate | What happens | Hold or rollback |
| --- | --- | --- |
| 1. Inventory | Ship a signed bridge first. Keep application ID, credential service, account, data roots and v1 importer. Identify CLI services, group owners, runner and outstanding writes. | Older 0.1.x users take the tested import route first. Unrecognized format, damaged base or conflicting account means read-only recovery. |
| 2. Compare | On each active computer, take snapshots and show before-and-after counts and full diffs. Preserve groups, ranks, off choices, pending reviews and held edits. | No auto-enrollment. A dormant machine must upgrade and reconcile its own drafts when it returns. Missing acknowledgments do not count as consent. |
| 3. Quiesce | Coordinate all known writers. Verify the old client and scheduled services are stopped or upgraded. Disable legacy new-device joining by an explicit, verified change where appropriate. | No reliable inventory means postpone cutover. A remote flag cannot stop an old binary that ignores it. Do not rely on the device list alone. |
| 4. Switch | Create the reviewed branch once. Verify its complete manifest and contents. Change a durable local owner pointer, adopt matching files and compare the rest. Stop legacy publishing. | Track the old head. Unexpected legacy writes become an isolated comparison. Never mirror in both directions or merge old execution grants into the new profile. |
| 5. Observe | Two clean passes, restart and re-open from another upgraded device. Keep the legacy snapshot and rollback record protected. | Rollback through the compatible bridge. Pause, preserve new edits, compare with the legacy snapshot and switch only after approval. Never blindly downgrade a database. |

### Existing groups can stay where they are

Compatible groups keep their repositories. A stricter client can hold incoming changes immediately. Older members cannot be protected by a local toggle on another machine. Gate new group formats and executable publications on supported membership or keep them disabled. Never auto-enable a group that someone turned off.

**Sources**

[AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Desktop identity](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/src-tauri/tauri.conf.json) · [Recovery policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/signin.rs#L137-L259) · [Personal Off](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/personal.rs#L331-L355) · [Architecture §24–27](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L580-L630) · [Synced choices](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/choices.rs#L1-L55) · [Import tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/tests/import.rs) · [Runner recovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L518-L618) · [#286](https://github.com/MehdiMamas/agent-sync/issues/286)

## 30. Choose the investment in stages

**Roadmap**

Estimates are engineering effort in person-days, including focused tests and documentation. These are planning ranges for an experienced contributor, not elapsed delivery promises.

| Stage and PRs | Days | Approval gate |
| --- | --- | --- |
| A    01–06   /   Experience | 11–19 | Understandable two-computer flow using fake data. Existing groups and settings remain reachable. |
| B    07–14   /   Safety | 20–36 | Verified preimages, durable review and refusal of unsafe writes. No silent conflict resolution in any path. |
| C    15–20   /   Transport | 14–24 | Measured request reductions, preserved content and no double publish after an ambiguous response. |
| D    21–28   /   Personal | 21–37 | Mixed-version migration and install-free Claude handoff. Opt in by category. No implicit group transfer. |
| E    29–37   /   Groups | 24–42 | First import, changed jobs and dependencies require decisions. Only one verified delivery owner remains. |
| F    38–45   /   Pilot | 16–32 | Typed Codex preview, platform gates, rollback and signed rollouts. Expand only after evidence. |

### Start small

The first three PRs total 5–9 days. A, B, C and the first global instruction handoff through PR 23 total 54–94 days if delivered in sequence. The full 45-slice envelope is 106–190 engineering days. Budget another 7–12 design and research days for interactive prototypes and two evaluation rounds. No new storage service is required.

> **Planning assumptions**
>
> One reviewable change per PR with a clear revert or pause. Excludes external review queues, fleet waiting time, unexpected provider work and unavailable test accounts. Prioritize safety fixes independently. Bring group safeguards forward for current members and gate new publication on them.

**Sources**

[Contributing](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/CONTRIBUTING.md) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [v2 parity](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-Parity.dc.html) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281)

## 31. Prove the first journey

**Delivery plan    /    A**

A review can stop here with useful improvements. No new file type is written. Existing links and group behavior stay reachable.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 01 | 1–2 | Correct claims and record coverage | Document actual personal kinds, consent, identity and backup behavior. Map every #300 requirement to an owner and a regression case. |
| 02 | 2–3 | Build a synthetic two-device fixture | Model the seven-item handoff, held edits and separate accounts. Add the Windows A and Mac B excerpt fixture on page 43. Use fake data only. |
| 03 | 2–4 | Measure work by scope | Expose checked, added, deferred, blocked and failed counts separately. Split endpoint counters by reason. Assert zero payload or identity in logs. |
| 04 | 2–4 | Offer My setup behind a flag | Reuse existing snapshots, add Computers and move Groups into the rail. Honor existing deep links, last group and dismissals. No new activation. |
| 05 | 2–3 | Add review-only setup screens | Use the synthetic fixture for the first and second computer. Test both themes, keyboard and compact flow. State limitations in existing builds. |
| 06 | 2–3 | Pin the regression baseline | Run explicit browser scenarios in CI. Keep existing screenshot comparisons and add the new states behind an independent baseline. Classify retries. |

> **Stop or reverse**
>
> Do not ship mock behavior. The first public slice can be accurate copy and counts. Use temporary design fixtures only in the documented mock path. A route flag can restore the previous navigation without touching data.

**Sources**

[Contributing](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/CONTRIBUTING.md) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Screenshot tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/e2e/screens.spec.ts) · [Action tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/tests/actions.rs) · [v2 parity](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-Parity.dc.html) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281)

## 32. Put safety before expansion

**Delivery plan    /    B**

Use independently testable policy and storage changes. Enable the guarded writer only when the recovery suite passes.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 07 | 2–4 | Define origin and operation records | Type origins and freeze preview inputs. Keep an excerpt’s source anchor and revision private. Reject a group writer receiving a personal record. |
| 08 | 2–4 | Introduce durable decisions | Append journal, receipt and review state with migration fixtures, newer-schema refusal and database snapshot checks. No writer switched yet. |
| 09 | 3–5 | Harden target resolution | Enforce safe paths, roots, modes and collision checks for supported filesystems. Route unsafe cases to a read-only explanation. |
| 10 | 2–4 | Centralize outgoing checks | Require scoped, fully scanned bytes before any upload, proposal or copy. Cover metadata and deny inline exceptions. No incomplete batch. |
| 11 | 3–5 | Capture verified raw backups | Protect complete originals before every replacement or removal, including settings, managed blocks and CLI adoption. Refuse low disk space. |
| 12 | 3–5 | Resume an interrupted apply | Persist operation phases and receipts. Check old, intended and unexpected bytes after each injected failure. Keep unrecognized files untouched. |
| 13 | 3–5 | Hold divergent edits | Replace automatic winner selection with a durable decision. Add per-item bases, deletion intent, text draft and 304 replay tests. |
| 14 | 2–4 | Expose compare and restore | Use one confirmation command in desktop and CLI. Preserve source versions and keep a restored path paused. Fail expired plan IDs. |

> **Stop or reverse**
>
> If a rollout fails, pause affected writes while keeping the readers and recovery controls. Never revert to a silent conflict winner after the new safety gate has been enabled.

**Sources**

[Properties](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/proptests.rs) · [Crash tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/tests/crash.rs) · [Import tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/tests/import.rs) · [Plan guards](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/plan_guards.rs) · [Secret scanner](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/secrets.rs#L1-L61) · [Atomic writes](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/atomic.rs#L14-L80)

## 33. Cut personal API costs first

**Delivery plan    /    C**

Establish the request model before making personal sync more frequent. Measure the historical path and the candidate against identical fixtures.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 15 | 2–3 | Classify failures and backoff | Preserve typed busy, privacy, stale-head, auth and throttle reasons. A 403 alone cannot trigger leave. Reproduce reset, 429 and offline recovery. |
| 16 | 2–4 | Coalesce renewal across callers | Add credential-store generation checks, expiry and deliberate sign-out tests. A concurrent restart must not spin or resurrect another account. |
| 17 | 3–5 | Compare transport candidates | Use a fake API to test bounded GraphQL and REST tree payloads, expected-head behavior, byte limits and response-loss recovery. Choose one for the next slice. |
| 18 | 3–5 | Add the chosen private writer | Implement only the selected initialized-repo path behind a capability check. Verify marker bootstrap, deletions, untouched paths and exact parent. |
| 19 | 2–4 | Make retries idempotent | Reconcile committed-but-unacknowledged writes. Keep a failed unit pending. Coalesce eligible device updates into the same approved pass. |
| 20 | 2–3 | Check idle and changed workloads | Compare total costs at 0, 1, 10 and 100 files with retries and fresh instances. Tune the optional shorter delay only after the budgets hold. |

> **Stop or reverse**
>
> Before live enablement, use a separately authorized disposable private repository. An inconclusive mutation blocks retry through another adapter. A feature flag can disable new writes without removing the ability to read and recover.

**Sources**

[Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [#281 follow-up](https://github.com/MehdiMamas/agent-sync/issues/281#issuecomment-7451336275) · [HTTP pipeline](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/pipeline.rs) · [Remote tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/remote.rs) · [Idle suite](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/idle.rs) · [HTTP client](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/client.rs#L275-L370) · [Refresh policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/src/secrets.rs#L59-L91)

## 34. Bring Claude Code to computer two

**Delivery plan    /    D**

Start with a complete narrow transfer. Expand one reviewed category at a time under the same inventory, approval and recovery rules.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 21 | 3–5 | Add a read-only upgrade inventory | Recognize both repo names, v1 import and existing sign-in. Detect conflicting identities, clients, schedules and owners. Preserve the current installation. |
| 22 | 3–5 | Create the isolated profile format | Validate versioned manifest and ref with a neutral initial tree. Test create-once, old main preservation and unknown writer refusal. Keep opt-in off. |
| 23 | 3–5 | Run the first safe end-to-end path | Gate desktop and CLI handoff by version and preview. Exclude imports. CLI join cannot silently strip personal lines. Mac B keeps its file and setting. |
| 24 | 3–5 | Patch portable Claude settings | Implement two typed keys with ownership and surgical updates. Test group overlays, unknown fields and deletion without removing local siblings. |
| 25 | 2–4 | Add named text skills | Select complete safe folders, detect aliases, show all resources and refuse an incomplete skill. Verify folder recovery. |
| 26 | 2–4 | Add agents and commands | Use the shared Markdown adapter with separate roles, front matter and capability checks. Verify names and reject unsafe dependencies. |
| 27 | 3–5 | Map opt-in memory | Add per-project folder pairing and per-file consent. Preserve current files and disabled choices. Reject guessed matches and adjacent transcripts. |
| 28 | 2–4 | Finish computer management | Separate pause, stop everywhere, device forget and GitHub access. Keep SSH and presence independently controlled. Verify stale client re-entry. |

> **Stop or reverse**
>
> Do not advertise the full category list before each adapter is enabled. On migration trouble, pause the new branch and compare saved originals through the compatibility build. Keep legacy history readable.

**Sources**

[Personal format](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/formats/personal.rs#L8-L45) · [Four kinds](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L112-L130) · [Scan roots](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/disk.rs#L216-L275) · [Settings filter](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/src/settings.rs#L55-L128) · [Pass order](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/src/pass.rs#L435-L518) · [Architecture §21–23](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L531-L579) · [SSH overview](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L111-L122) · [#174](https://github.com/MehdiMamas/agent-sync/issues/174) · [#175](https://github.com/MehdiMamas/agent-sync/issues/175)

## 35. Make group use a separate decision

**Delivery plan    /    E**

New local consent gates may ship before the broader personal redesign. The final cutover needs the recovery and ownership work from earlier stages.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 29 | 2–4 | Split access from activation | Create or accept membership without local effects. Reuse the same inert inventory for an existing private group. Verify real permissions. |
| 30 | 3–5 | Review the accepted result | Review initial content, additions, replacements and removals. Preserve declines across changing versions. Test multiple authors and offline undo. |
| 31 | 3–5 | Apply only selected contributions | Import only the proven, nonduplicated result. Count each rule once. Preserve an edit during leave. Gate hooks separately from settings. |
| 32 | 2–4 | Isolate the group composer | Scan the exact excerpt and check role and PR head. Share X alone. Never shorten the personal file or deliver a group change to B. |
| 33 | 3–5 | Bind jobs to local permission | Separate preferences from grants. Recheck at scheduling and dispatch. Test a changed prompt, stale timer, revocation and bounded rule. |
| 34 | 3–5 | Trial the plugin provider | With future authorization, test private access, HTTPS, exact artifact inspection and update control. Keep the current provider if any gate fails. |
| 35 | 3–5 | Install only approved revisions | Add one provider interface and local receipt. Show portable personal plugin references and the group install review. Verify no duplicate installation. |
| 36 | 2–4 | Detect runner ownership | Read-only comparison of scheduler, phase and files against approved fixtures. Suppress automatic migration or healing during cutover. |
| 37 | 3–5 | Switch one writer safely | Replay closed #286. Verify one writer per device after reboot, interruption and rollback. Count expanded instructions independently. |

> **Stop or reverse**
>
> Keep old groups readable. If a plugin or runner test fails, freeze that transition while ordinary approved categories continue. Never activate both providers.

**Sources**

[Review gate](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/review.rs#L49-L130) · [Proposal branches](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/proposals.rs#L1-L75) · [Job registration](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/jobs.rs#L443-L527) · [Plugin actions](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/plugins.rs#L301-L351) · [Runner handoff](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L355-L445) · [Runner recovery](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/runner.rs#L518-L618) · [#286](https://github.com/MehdiMamas/agent-sync/issues/286)

## 36. Pilot Codex and complete rollout

**Delivery plan    /    F**

These slices use the same guarantees as Claude. Deliver a useful personal setup even if an optional integration remains unavailable.

| PR | Days | One change | Acceptance condition |
| --- | --- | --- | --- |
| 38 | 2–4 | Resolve Codex without activation | Add an off-by-default personal tab. Show roots, effective override and exclusions with synthetic fixtures. Zero account or model calls. |
| 39 | 2–4 | Add global instructions | Apply selected user AGENTS.md only. Hold overrides, project roots, conflicting local text and unsupported encodings. |
| 40 | 2–4 | Patch one Codex key | Use a preserving TOML edit for a validated top-level field. Keep unsupported values, profile overrides, trust and credentials untouched. |
| 41 | 2–4 | Support text-only user skills | Select a single-file folder and reject links, additional content and policy conflicts. Check a root distinct from CODEX_HOME. |
| 42 | 2–4 | Verify report privacy | Pair client redaction and a preview of audience with queue cancellation. Test account switch and ensure payloads never appear in relay logs. |
| 43 | 2–4 | Guard updates and rollback | Keep the signed updater and headless archive flow. Verify refusal of bad signatures, interrupted installs, saved credentials and recovery on restart. |
| 44 | 3–5 | Run the compatibility gate | Run the OS matrix and page 43 fixture. Verify personal bytes, effective counts, no group input on B and a safe second leave. Use synthetic CI output only. |
| 45 | 1–3 | Promote only proven paths | Update parity fixtures and docs, review pilot evidence, and enable one compatible cohort. Remove obsolete routing only after a separate sunset review. |

> **Stop or reverse**
>
> Codex remains opt-in until exclusions and preservation pass. Keep a per-category off switch that retains files and decisions. Avoid mandatory new services, permissions or sign-ins for current members.

**Sources**

[Codex instructions](https://developers.openai.com/codex/guides/agents-md/) · [Codex skills](https://developers.openai.com/codex/skills/) · [Config reference](https://developers.openai.com/codex/config-reference/) · [CLI tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/tests/cli.rs) · [Relay E2E](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/test/e2e.test.ts) · [CI workflow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/.github/workflows/ci.yml) · [Bench workflow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/.github/workflows/bench.yml)

## 37. What must be true before release

**Validation**

The repository already has useful properties, failure injection, mocked network tests and UI scenarios. Extend those seams with the same fixtures across boundaries.

| Suite | Add these cases | Acceptance signal |
| --- | --- | --- |
| Engine properties | Two and three computers, event order permutations, repeat plans, newline changes, dropped lines, unknown choices and edit versus delete. | Converge after authorized choices and stable inputs. A refused or ambiguous item never mutates. No private source enters a group plan. |
| Disk and store | Kill before and after every mutation and receipt. Include torn DB/base, locked file, full disk, unsafe roots and concurrent editor saves. | Every original or absence is recoverable. No orphan grants, unbacked replacement or repeated confirmed upload. Restore is itself reversible. |
| GitHub adapter | Mock missing, empty and truncated trees, known blobs, partial reads, stale parent, 304, 401, 403, 404, 409, 422, 429, 5xx and response loss. | No unintended branch, deletion or account change. Exact path set and bytes verified. No duplicate write. Respect throttling. |
| Actions and CLI | Start manual, daemon and timer together. Change user, group, permissions, payload and cwd. Invoke stale scheduler receipts with fake executors. | At most one writer. Zero unapproved activations, jobs, plugins or hook calls. CLI and UI agree on scope, plan and result. |
| UI and relay | Test both themes, line selection, restore, cancellation, queues, old links, report audience and redaction using synthetic markers. | No credential, private content or absolute path in test logs, sent reports or screenshots. No outbound traffic from an inert preview. |

### Keep the existing checks

Require repository checks, Windows/macOS/Linux CI and fresh review. Record actual commands, OS, exits, counts and retries. A retry-only pass in a safety test blocks promotion. Add explicit Playwright coverage. Run page 43 through desktop and CLI fixtures. Assert exact outgoing bytes, expanded instruction counts, B’s untouched setting and A’s local edit after leaving.

**Sources**

[Properties](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/proptests.rs) · [Plan guards](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/plan_guards.rs) · [Memory test](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/engine/tests/memory_fixed_point.rs) · [Crash tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/fs/tests/crash.rs) · [Import tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/tests/import.rs) · [Remote tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/remote.rs) · [HTTP pipeline](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/pipeline.rs) · [Action tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/tests/actions.rs) · [CLI tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/cli/tests/cli.rs) · [Relay E2E](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/test/e2e.test.ts) · [Screenshot tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/e2e/screens.spec.ts) · [Quiet tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/store/tests/quiet.rs) · [Relay redaction](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/relay/test/redact.test.ts)

## 38. Release gates that can fail

**Validation**

These are proposed targets. There has been no production trial, external participant study or live GitHub benchmark in this review.

### Usability and accessibility

Run two rounds with five people each, including nonterminal users and existing group members. Use fictional accounts in a controlled prototype. In the second round, at least four of five should connect two computers unaided in under three minutes of active time, excluding GitHub and downloads. All five must correctly identify what is shared, what stays local and whether a job will run. Any unintended disclosure or activation blocks rollout.

Check 880 × 640 and 640 × 480, 200% text, keyboard-only, reduced motion, long translations, Windows high contrast, NVDA and VoiceOver. Require visible focus and labels beyond color. Target 4.5:1 for normal text and 3:1 for essential controls. Validate destructive and executable controls with assistive technology.

### Performance and noise

Keep the 15 MiB installer and 200 KiB gzipped JS gates. Retain the existing 424 requests per idle hour test for three groups plus personal. Distinguish logical requests from counted REST quota, GraphQL points and secondary throttles. Reconcile the 30 versus 40 MB tray targets by measuring current OS baselines and choosing the stricter 30 MB goal before claiming compliance.

Compare one-hour idle and change workloads and a 24-hour restart test. Target zero informational toasts, no duplicate action per unresolved cause, zero unexpected renewals and no per-file blob posts for eligible batched writes. Keep a local request breakdown and published synthetic traces without account details.

> **Pilot and stop**
>
> After authorization, progress from fake fixtures to disposable accounts, then opt-in users. Stop immediately on a missing original, wrong owner, duplicate schedule, leaked content, invalid update or repeated unexplained cost regression. Pause the affected writer and preserve recovery data.

**Sources**

[Bench workflow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/.github/workflows/bench.yml) · [Installer size](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/scripts/check-installer-size.mjs) · [UI size](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/app/ui/scripts/size.mjs) · [Idle suite](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/github/tests/idle.rs) · [Action tests](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/tests/actions.rs) · [v2 budgets](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/blueprint/project/v2-Budgets.dc.html) · [Architecture §11](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md#L307-L321) · [CI workflow](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/.github/workflows/ci.yml) · [#144](https://github.com/MehdiMamas/agent-sync/issues/144) · [WCAG text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) · [WCAG controls](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)

## 39. Replay known field failures

**Validation**

Closed reports provide specific regression fixtures. The historical issue is evidence of a past failure, never evidence that it still occurs in the pinned release.

| History | Reproduce in isolation | Required outcome |
| --- | --- | --- |
| #197 | Interrupt persistence while updating a base snapshot. | Recognize damage. Recover the prior known state or request comparison. Never infer empty files or deletions. |
| #159 and #169 | Alternate LF and CRLF, then change JSON field order between older and newer clients. | Stable logical comparison. Preserve unknown fields. A second idle pass generates no commit. |
| #174 and #175 | A local marketplace uses a directory path. A portable settings patch arrives from another computer. | Keep the complete local object intact. Never send a path or leave a half-valid marketplace descriptor. |
| #176 and #144 | Expire a headless sign-in under network trouble and quota pressure. Restart both clients. | Recover only the right account. No false expiry, repeated credential loop, hourly quota burst or silent abandoned sync. |
| #286 and #111 | Replay the closed duplicate-delivery report with a stale On choice. Separately change a plugin folder with the same listing. | No second copy of a rule or hook. Changed content invalidates the old grant and becomes reviewable before installation. |
| #87 and #247 | Use a minimal launchd environment and a Windows user session with a background check. | Show missing dependencies without launching a job. No visible console flash during routine checks. |
| #119 and #127 | An existing user with synced choices enrolls a second computer, then leaves the group on the first. | Membership intent follows the person. Execution cannot start on the new machine without a valid local grant. Leaving invalidates future runs. |

> **Account for stale clients**
>
> Test a sleeping device after a remote delete, a lost-device list edit and a newer schema. Require an explicit rejoin comparison. A forgotten device is not a revoked credential.

**Sources**

[#197](https://github.com/MehdiMamas/agent-sync/issues/197) · [#159](https://github.com/MehdiMamas/agent-sync/issues/159) · [#169](https://github.com/MehdiMamas/agent-sync/issues/169) · [#174](https://github.com/MehdiMamas/agent-sync/issues/174) · [#175](https://github.com/MehdiMamas/agent-sync/issues/175) · [#176](https://github.com/MehdiMamas/agent-sync/issues/176) · [#144](https://github.com/MehdiMamas/agent-sync/issues/144) · [#286](https://github.com/MehdiMamas/agent-sync/issues/286) · [Access loss](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/crates/actions/src/sync.rs#L182-L204) · [#111](https://github.com/MehdiMamas/agent-sync/issues/111) · [#87](https://github.com/MehdiMamas/agent-sync/issues/87) · [#247](https://github.com/MehdiMamas/agent-sync/issues/247) · [#119](https://github.com/MehdiMamas/agent-sync/issues/119) · [#127](https://github.com/MehdiMamas/agent-sync/issues/127)

## 40. What must survive the redesign

**Acceptance**

Issue #300 can be judged one behavior at a time. Screen numbers refer to the design walkthrough. The implementation plan is conditional on the review outcomes.

| Required behavior | Where to look | Proposed delivery |
| --- | --- | --- |
| Windows, macOS, Linux and headless CLI | Screens 05 and 24. Keep native windows and CLI parity, locks, JSON and server updates. | PRs 04, 14, 23, 43–44 |
| Owner-controlled private GitHub repositories | Screens 01–05 and 22. Verify identity, audience and ref. No sync payload through the relay. | PRs 07, 15, 18, 21–23 |
| No implicit personal-to-group transfer | Screens 11–13 and 19–20. Only the reviewed excerpt crosses scopes. Pages 42–43 verify that the personal original survives sharing and leaving. | PRs 07, 10, 24, 27, 29–32 |
| Accept or decline instructions | Screens 14–15. Review first import and replacements. Preserve declined removals privately. | PRs 13–14, 29–31 |
| Backup before change, no silent overwrite | Screens 05–07 and 23. Preserve raw originals, defer divergence, restore on one computer. | PRs 08–14 |
| Scan before sharing and protect credentials | Screens 02 and 20. Scan final outgoing bytes. Preserve local sign-in and redact diagnostics. | PRs 03, 10, 16, 42 |
| Jobs only with permission | Screens 16–18. Separate hooks and plugins. Recheck local grants before execution. | PRs 31, 33–35 |
| Automatic app updates and safe migration | Screens 08–09 and 21–23. Keep identities, groups and user files. Never enable a second writer. | PRs 21–23, 28, 36–37, 43–45 |

### Recommended first vote

Take the personal home and review-first defaults. Keep the existing stack and quiet recovery. Blend the one-writer goal with a measured transport trial and an explicit plugin gate. Defer broad Codex support until the narrower personal pilot proves portable.

**Sources**

[Issue #300](https://github.com/MehdiMamas/agent-sync/issues/300) · [Blueprint #224](https://github.com/MehdiMamas/agent-sync/issues/224) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Contributing](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/CONTRIBUTING.md) · [Security policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/SECURITY.md)

## 41. What this review verified

**Evidence**

Source analysis and browser observation are separate from the proposed behavior. The exercise used synthetic examples. It included no application changes or real account tests.

### Pinned public source

MehdiMamas/agent-sync, main, v2.2.6, 9 December 2026. The source links in this report resolve to that revision. GitHub issue and external documentation links remain live.

> **a125fe7448b206c902c275a95f429d5f7be6ac90**
>
> Issue #300 was open with zero comments at 20:31 UTC on 30 December 2026. The checked main tip still matched the pin. Security fixes and documentation can change while design work is paused. Compare the current tip and comments again before acting.

### Isolated browser exercise

On Linux x86-64, inspected dependency scripts and ran a copy of app/ui with frozen dependencies and lifecycle scripts disabled. The browser used the documented fake backend through local Vite, with a separate empty home, no Tauri bridge and nonlocal page requests blocked. The original checkout remained clean. The source review also cross-checked closed issues and the four comparison projects at their pinned revisions.

Both browser harnesses completed with exit code 0. The 19 initial scenarios and 5 follow-ups yielded 96 views at 880 × 640 and 640 × 480, light and dark. Replayed the fake device-code return to Groups, opened the line picker, declined three lines and inspected the saved conflict view. Zero uncaught page errors or external page requests were recorded. The harness deliberately stopped Vite after capture.

### What remains untested

The companion’s 24 paired screens are original illustrations. No new UI, migration, plugin, runner or transport has been implemented. No real home directories, private group code, credential stores, GitHub sign-in, live writes, native scheduler, installer or updater were exercised. No Rust, relay, full CI or production performance claim is made. Future controlled tests require separate approval.

**Sources**

[Issue #300](https://github.com/MehdiMamas/agent-sync/issues/300) · [Pinned release](https://github.com/MehdiMamas/agent-sync/commit/a125fe7448b206c902c275a95f429d5f7be6ac90) · [README](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/README.md#L55-L65) · [Architecture](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/docs/architecture.md) · [AGENTS guide](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/AGENTS.md#L4-L32) · [Contributing](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/CONTRIBUTING.md) · [Security policy](https://github.com/MehdiMamas/agent-sync/blob/a125fe7448b206c902c275a95f429d5f7be6ac90/SECURITY.md) · [Blueprint #224](https://github.com/MehdiMamas/agent-sync/issues/224) · [Plan #292](https://github.com/MehdiMamas/agent-sync/issues/292) · [Request costs #281](https://github.com/MehdiMamas/agent-sync/issues/281) · [PR #293](https://github.com/MehdiMamas/agent-sync/pull/293) · [PR #295](https://github.com/MehdiMamas/agent-sync/pull/295)


[Continue to sections 42–43. Sharing evidence and proposed acceptance test](Sharing.md)
