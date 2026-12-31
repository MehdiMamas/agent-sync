# Agent Sync on a second computer

A design and implementation proposal for [#300](https://github.com/MehdiMamas/agent-sync/issues/300), based on [v2.2.6](https://github.com/MehdiMamas/agent-sync/commit/a125fe7448b206c902c275a95f429d5f7be6ac90). All mockups use fictional people, devices, repositories and files.

Mira signs in on Travel and sees what would arrive from Desk. Four files and two settings are new. One instruction file differs. She can review the six additions now and leave both copies of the seventh item intact. Joining a group is optional.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="Dark/05-second.png">
  <img src="Light/05-second.png" alt="Travel offers six additions and holds a conflicting CLAUDE.md for comparison." width="880">
</picture>

[Light screen](Light/05-second.png) · [Dark screen](Dark/05-second.png) · [Compare the files](Design.md#06-inspect-the-actual-content)

## What to review

| Question | Where to look |
| --- | --- |
| Can a newcomer connect two computers without a terminal? | [First run and personal sync](Design.md#01-start-with-one-person), [conflict handling](Design.md#07-keep-both-originals) and [the everyday view](Design.md#08-make-home-answer-one-question) |
| What stays personal when someone joins a group? | [Invitation](Design.md#12-separate-invitations-from-setup), [line review](Design.md#14-approve-selected-lines) and [sharing an excerpt](Sharing.md) |
| What would change under the hood? | [Technical proposal](Proposal.md), [Codex boundaries](Proposal.md#13-give-codex-a-small-typed-adapter) and [migration](Proposal.md#29-move-each-installation-exactly-once) |
| Where could work start? | [The staged plan](Proposal.md#30-choose-the-investment-in-stages), [release tests](Proposal.md#37-what-must-be-true-before-release) and [the Windows and Mac fixture](Sharing.md#43-share-once-keep-both-computers-whole) |

## The first decision

Keep personal instructions available on every personal computer. Share a reviewed copy of a selected passage and keep a private link to its source. If the group sends it back, omit only the verified duplicate from the local import. Uncertain matches wait for review.

Keep the existing Rust engine, private GitHub storage and desktop stack. Start with Claude Code. Pilot a narrow, separately selected Codex profile that excludes credentials, sessions, conversations and personal memory by default.

## Read offline

- [Design walkthrough](Agent-Sync-Design.pdf) with 24 proposed screens in both themes, annotations and usability questions
- [Technical proposal](Agent-Sync-Proposal.pdf) with source links, alternatives, risks, estimates and acceptance criteria

This proposal adds documentation and illustrations only. The Windows and Mac scenario is a proposed test. [Evidence and limits](Proposal.md#41-what-this-review-verified) distinguish the existing mock UI exercise from the proposed changes.
