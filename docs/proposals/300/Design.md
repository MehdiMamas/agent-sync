# Agent Sync · Design notes

Design proposal for [issue #300](https://github.com/MehdiMamas/agent-sync/issues/300). All examples are fictional. Each screen is included in light and dark variants.

Use the [annotated PDF](Agent-Sync-Design.pdf) to compare the same state in both themes. Start with [computer two](#05-add-a-second-computer) or [group review](#14-approve-selected-lines).

These are illustrations and test hypotheses. No controls are connected to an app.

## 01. Start with one person

**Sign in once on each computer.** The lead action connects GitHub. Explain why it asks for private repository access before the browser opens. No group vocabulary is needed to start.

**Separate connection from consent.** Keep files in place through sign-in. If someone only wants an invitation, “Not now” after sign-in leads to a quiet home with Groups available.

**Usability check.** Ask a first-time user where their files will live and whether a friend can already see them.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/01-welcome.png">
  <img src="Light/01-welcome.png" alt="Proposed screen 01. Start with one person." width="880">
</picture>

[Light](Light/01-welcome.png) · [Dark](Dark/01-welcome.png)

## 02. Finish in the browser

**Give people a way back.** Keep the code, GitHub domain, copy action and expiry together. Returning from the browser should show progress without an extra Continue step.

**Make recovery predictable.** Use the server’s expiry and poll interval. Cancel stops polling. Offer a fresh code on expiry. Never send code or clipboard contents to diagnostics.

**Usability check.** Try cancel, deny, expire, offline and switch accounts. A different account must never inherit the other setup.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/02-signin.png">
  <img src="Light/02-signin.png" alt="Proposed screen 02. Finish in the browser." width="880">
</picture>

[Light](Light/02-signin.png) · [Dark](Dark/02-signin.png)

## 03. Choose what travels

**Show real, local counts.** Desk is a fictional first computer. This frame shows Mira’s choices. Start unselected, expand each row to individual files or keys, and name the exclusions.

**Give empty states an exit.** No Claude Code files yet? Offer “Set up later” or a separate Codex preview. Never create empty configuration to make discovery look successful.

**Usability check.** People should be able to choose five files and two settings without selecting memory or installing a plugin.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/03-start.png">
  <img src="Light/03-start.png" alt="Proposed screen 03. Choose what travels." width="880">
</picture>

[Light](Light/03-start.png) · [Dark](Dark/03-start.png)

## 04. Save the first version

**Use a named destination.** Show the account and intended private repository before creating it. An existing repository needs a verified identity, compatible marker and a compare step.

**Make the commitment explicit.** This state follows content review. Show the exact bytes or key values first. Describe future sync. A secret, unrecognized file or changed scope returns to review.

**Usability check.** Cancel leaves no repository or uploaded content. After approval verify privacy, upload and confirm the remote version before showing success.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/04-firstreview.png">
  <img src="Light/04-firstreview.png" alt="Proposed screen 04. Save the first version." width="880">
</picture>

[Light](Light/04-firstreview.png) · [Dark](Dark/04-firstreview.png)

## 05. Add a second computer

**Recognize a returning owner.** Travel signs into the same account. Show what will arrive, what matches and what differs. Preflight the local destinations without modifying them.

**Let one conflict wait.** The main action reviews six additions. The seventh item stays untouched on both sides. With an empty destination, show one review of all seven items.

**Usability check.** A clean install should complete after sign-in, review and confirmation, without naming a repository or creating a group.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/05-second.png">
  <img src="Light/05-second.png" alt="Proposed screen 05. Add a second computer." width="880">
</picture>

[Light](Light/05-second.png) · [Dark](Dark/05-second.png)

## 06. Inspect the actual content

**Review before activation.** The selected skill shows every line and its final location. Other rows open files or before-and-after keys. Large sets get a continuous, searchable view.

**Keep the scope narrow.** This is a reviewed state. No prechecked grants. Text can steer a coding agent. Hold extra files, linked content, scripts or changed bytes for a fresh decision.

**Usability check.** Keyboard users can inspect each item, unselect any one and see the final count. Nothing in a preview can execute or load external content.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/06-inspect.png">
  <img src="Light/06-inspect.png" alt="Proposed screen 06. Inspect the actual content." width="880">
</picture>

[Light](Light/06-inspect.png) · [Dark](Dark/06-inspect.png)

## 07. Keep both originals

**Say what each choice changes.** Use Travel, use Desk or edit a combined result. Neither side is selected by default. A combined sample is shown here. “Decide later” persists across restarts.

**Make saving recoverable.** Check both versions again. Back up the originals before changing anything. A newer edit cancels the plan. A delivery failure leaves an explicit pending state.

**Usability check.** Reopen this exact conflict after a crash. Both originals and any local draft must still be available. Never send the result to a group.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/07-conflict.png">
  <img src="Light/07-conflict.png" alt="Proposed screen 07. Keep both originals." width="880">
</picture>

[Light](Light/07-conflict.png) · [Dark](Dark/07-conflict.png)

## 08. Make home answer one question

**Is this computer current?** Name the computer, scope, checked item count and last verification. A check of Travel says nothing about Desk beyond its recorded contact. Do not use a global green check.

**Keep optional features in reach.** One stable rail keeps personal work first. Review collects pending decisions, History holds events, Groups has its own area, and Settings holds app preferences.

**Usability check.** A pending file replaces success with a count and a Review action. An unavailable second computer never looks current by implication.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/08-home.png">
  <img src="Light/08-home.png" alt="Proposed screen 08. Make home answer one question." width="880">
</picture>

[Light](Light/08-home.png) · [Dark](Dark/08-home.png)

## 09. Explain how to add a device

**Provide three familiar steps.** Install on the other computer, sign in to the same account and compare. A download link should use the existing signed release route. Never ask someone to copy a token.

**Keep device management honest.** Rename, pause here, forget a listing and stop future enrollment have different effects. A lost device requires a separate GitHub access review. Local copies may remain.

**Usability check.** The user can distinguish a last check-in from a successful transfer, and knows that removing a row cannot revoke a stolen credential.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/09-devices.png">
  <img src="Light/09-devices.png" alt="Proposed screen 09. Explain how to add a device." width="880">
</picture>

[Light](Light/09-devices.png) · [Dark](Dark/09-devices.png)

## 10. Try Codex separately

**Offer a small, visible scope.** This personal preview is off initially. The two checked items are sample selections. Show exact global paths after resolving the user’s roots on each machine.

**Respect effective configuration.** A local override takes priority here. Leave both instruction files untouched. Never copy Claude instructions into Codex, infer project trust or import provider credentials.

**Usability check.** Confirm a text skill and a supported key can be previewed independently. Unknown syntax, policy or file ownership holds the affected item.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/10-codex.png">
  <img src="Light/10-codex.png" alt="Proposed screen 10. Try Codex separately." width="880">
</picture>

[Light](Light/10-codex.png) · [Dark](Dark/10-codex.png)

## 11. Choose a memory explicitly

**Pair projects by hand.** The owner has opted into one Claude memory file. Use local folder pickers at both ends and a private project alias. Never use two matching names as proof of identity.

**Treat notes like sensitive text.** Preview the exact file and size. Exclude transcripts and adjacent files. Keep disabled files locally. Explain that turning sync off does not erase Git history.

**Usability check.** A renamed project or an ambiguous match must block the write. No memory item may appear in the group composer, even after selection here.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/11-memory.png">
  <img src="Light/11-memory.png" alt="Proposed screen 11. Choose a memory explicitly." width="880">
</picture>

[Light](Light/11-memory.png) · [Dark](Dark/11-memory.png)

## 12. Separate invitations from setup

**Name the person and repository.** An invitation can require accepting access on GitHub before the contents are readable. Say what membership reveals and offer Decline without pressure.

**Offer the same review to everyone.** Existing access skips the invitation step. An inaccessible or public repository stays blocked. An empty new group starts without copies of anyone’s setup.

**Usability check.** Leaving after step one must install nothing. Show how to leave GitHub membership separately from stopping local participation.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/12-groupjoin.png">
  <img src="Light/12-groupjoin.png" alt="Proposed screen 12. Separate invitations from setup." width="880">
</picture>

[Light](Light/12-groupjoin.png) · [Dark](Dark/12-groupjoin.png)

## 13. Pick what to review

**Access is a valid stopping point.** A member has selected one row to inspect. Nothing is active by default. Show which items can steer an agent, run a program, or run on a schedule.

**Hold name collisions.** A personal skill already uses the proposed name. Compare origins, keep the existing one or choose a supported separate name. Never let group order pick a winner.

**Usability check.** Cancelling leaves the account with access only. Even a group with automatic preferences cannot silently activate a first import.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/13-grouppreview.png">
  <img src="Light/13-grouppreview.png" alt="Proposed screen 13. Pick what to review." width="880">
</picture>

[Light](Light/13-grouppreview.png) · [Dark](Dark/13-grouppreview.png)

## 14. Approve selected lines

**Show the first version too.** Render plain text, the complete change and the accepted result. The user chose the first addition and rejected the second. An undecided line must not become an acceptance.

**Keep decisions local by default.** Preserve personal text and preview any managed reference as a separate physical edit. Declines never go to the group. Attribution provides context, never authority.

**Usability check.** After accepting one addition, reopening the same version must not re-prompt. Undo in History changes only the member’s own projection.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/14-groupreview.png">
  <img src="Light/14-groupreview.png" alt="Proposed screen 14. Approve selected lines." width="880">
</picture>

[Light](Light/14-groupreview.png) · [Dark](Dark/14-groupreview.png)

## 15. Keep a declined line

**Treat a replacement as one choice.** A later group change removes one accepted line and adds a replacement. Show both halves together. A deletion alone offers Remove or Keep, with the exact result below.

**Remember the decision correctly.** Declining preserves the accepted line. A changed version gets reviewed against that result. If context drift makes a line ambiguous, show the whole file again.

**Usability check.** Reject this replacement, then sync twice and restart. The previous line must still be present and the earlier declined addition must stay out.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/15-updatehunk.png">
  <img src="Light/15-updatehunk.png" alt="Proposed screen 15. Keep a declined line." width="880">
</picture>

[Light](Light/15-updatehunk.png) · [Dark](Dark/15-updatehunk.png)

## 16. Separate preferences and hooks

**Compare each setting by value.** The group prefers a different display setting. A choice opens a preview of the effective local value, the owner and what happens if this group is removed.

**Block unverified execution.** A hook can launch a program after a tool runs. Show the exact event, matcher, command and source as inert text. This invented executable cannot be verified and stays blocked.

**Usability check.** Accepting an ordinary setting cannot enable the hook. A hidden script, new argument or new event must invalidate any earlier approval.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/16-settingsdraft.png">
  <img src="Light/16-settingsdraft.png" alt="Proposed screen 16. Separate preferences and hooks." width="880">
</picture>

[Light](Light/16-settingsdraft.png) · [Dark](Dark/16-settingsdraft.png)

## 17. Inspect a plugin without running it

**Review the whole package.** Show source, immutable revision, version, files and capabilities. A friendly description or absence of hooks is no guarantee. “Keep off” is the low-risk exit.

**Install is a later decision.** Only offer installation details if the provider can install exactly the inspected revision. Name dependencies and local effects. A new revision needs a fresh decision.

**Usability check.** Receiving, joining, viewing and declining must produce zero install calls. Changing a file after review invalidates the installation plan.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/17-plugin.png">
  <img src="Light/17-plugin.png" alt="Proposed screen 17. Inspect a plugin without running it." width="880">
</picture>

[Light](Light/17-plugin.png) · [Dark](Dark/17-plugin.png)

## 18. Decide what may run later

**Name time and authority.** Show prompt, local time and zone, resolved folder, permissions, arguments, timeout and missed-run behavior. Scheduling grants no immediate run. Plan mode alone is no sandbox.

**Keep future rules exceptional.** The optional control opens a second review of limits and duration. Leave it off. A rule cannot silently expand permissions or follow the person to another computer.

**Usability check.** Change the folder or prompt before the next run. The old grant must fail. A Stop action must cancel future runs and explain any running job.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/18-job.png">
  <img src="Light/18-job.png" alt="Proposed screen 18. Decide what may run later." width="880">
</picture>

[Light](Light/18-job.png) · [Dark](Dark/18-job.png)

## 19. Share a deliberate copy

**Start with a clean draft.** Choose a named group first. Type new text or explicitly copy an eligible excerpt. No live link, automatic seeding, attachments, metadata or neighboring private lines.

**Name who can see it.** Show the exact patch, source role, target file, account visibility and scan result. Hosts see a separately labeled publish action. A merge cannot approve a member’s local use.

**Usability check.** Cancel or switch groups and confirm the destination cannot inherit the previous draft. Recheck the same bytes and target on send.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/19-share.png">
  <img src="Light/19-share.png" alt="Proposed screen 19. Share a deliberate copy." width="880">
</picture>

[Light](Light/19-share.png) · [Dark](Dark/19-share.png)

## 20. Stop before the first upload

**Protect the original.** Flag the relative file, line number and type. Mask the suspected value. Only the staged copy can be edited. Do not provide an inline bypass or submit a partial batch.

**Preview again after edits.** Rescan the full outgoing payload before any content is sent. A clear scan means no pattern matched. It cannot certify that sensitive details are absent.

**Usability check.** A blocked proposal produces no blobs, branch, issue, report or content log. Cancel discards the draft without touching the source.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/20-blocked.png">
  <img src="Light/20-blocked.png" alt="Proposed screen 20. Stop before the first upload." width="880">
</picture>

[Light](Light/20-blocked.png) · [Dark](Dark/20-blocked.png)

## 21. Keep ordinary retries quiet

**Preserve the last verified state.** Show pending edits, the last good check and the next attempt. Retry compares again before sending. Do not show an expired-login dialog just because the network is unavailable.

**Use history for routine events.** Successful checks, harmless retries and downloaded updates need no interruption. Diagnostics contain counts and categories. A report has its own redacted preview.

**Usability check.** Check the tray and History after going offline twice. Keep one pending state and no repeated alert. A manual retry must respect server backoff.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/21-quiet.png">
  <img src="Light/21-quiet.png" alt="Proposed screen 21. Keep ordinary retries quiet." width="880">
</picture>

[Light](Light/21-quiet.png) · [Dark](Dark/21-quiet.png)

## 22. Stop when privacy changes

**Name the failed boundary.** In this example the personal repository is now public. Pause the affected account’s transfers. Explain prior exposure without implying that making it private erases history.

**Offer a safe repair.** Open verified repository settings without credentials in the URL. Review access, replace exposed credentials and recheck identity, privacy and pending changes before resuming.

**Usability check.** Repeated ticks must produce no uploads and one persistent action. An offline check must never be mislabeled as confirmed public exposure.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/22-failure.png">
  <img src="Light/22-failure.png" alt="Proposed screen 22. Stop when privacy changes." width="880">
</picture>

[Light](Light/22-failure.png) · [Dark](Dark/22-failure.png)

## 23. Restore on this computer

**Show the exact reversal.** History identifies the original backup, local path, date, scope and verified contents. Show what differs from the current file. Back up today’s version before restoring.

**Do not turn restore into a push.** Pause that path on Travel. Offer a later comparison before publishing the result elsewhere. Preserve unrelated personal text and managed contributions.

**Usability check.** Test a damaged backup, changed target and full disk. Each must leave the current version untouched with a specific recovery action.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/23-recovery.png">
  <img src="Light/23-recovery.png" alt="Proposed screen 23. Restore on this computer." width="880">
</picture>

[Light](Light/23-recovery.png) · [Dark](Dark/23-recovery.png)

## 24. Fit a small window

**Keep the decision visible.** At 640 × 480 the rail becomes a labeled menu. The current account and scope remain available. Keep direction, counts, unresolved differences and the safe exit in the flow.

**Support zoom and long paths.** At larger text sizes stack rows, allow vertical scroll and keep actions reachable. Use a single-column diff with removed and added labels. Avoid clipping meaningful path endings.

**Usability check.** Test with keyboard, screen reader, long translated strings, high contrast and 200% text. Zoom must never conceal a held file or turn Cancel into confirmation.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/24-compact.png">
  <img src="Light/24-compact.png" alt="Proposed screen 24. Fit a small window." width="640">
</picture>

[Light](Light/24-compact.png) · [Dark](Dark/24-compact.png)
