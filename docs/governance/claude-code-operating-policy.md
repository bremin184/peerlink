# Claude Code operating policy

**Status:** proposed from PL-GOV-001; owner approval pending. This is the detailed policy; the root `CLAUDE.md` contains the shorter day-to-day summary.

## Autonomy inside an assignment

Claude Code may inspect repository status/history and files, edit files in the assigned scope, create/switch local task branches in an existing repository, run relevant validation, prepare local commits when task-authorized and draft PR descriptions/reports. It must read product requirements and authoritative component specs first, preserve unassigned changes, and report exact actions and evidence.

## Explicit owner approval required

Approval is required before any remote push (including a task branch), PR merge, repository setting/access/visibility change, remote branch deletion, force-push, release/publication/package upload, signing operation, licensing change or use/change of repository secrets. A one-time approval names the specific action and destination and does not authorize future actions. Owner approval does not waive CI/security gates.

## Always prohibited

Never print, copy into docs/commits, or transmit credentials; commit secrets; disable/bypass security checks to make a change pass; misrepresent validation; use destructive Git commands to discard user work; implement an architecture change silently; or claim pushed/merged/released status absent successful evidence. If a secret appears in a diff, stop, remove it from staged changes safely, notify the owner without repeating the value, and recommend rotation if exposure may have occurred.

## Required report

For each task, report changed files, branch, commits (if any), commands run and result, validation not run and why, deviations, remaining risks/open decisions, and any approval-required next action. Never include secret values or unredacted private diagnostics.

## Related

[Repository/Git](repository-and-git-governance.md), [handoff](agent-handoff-and-command-chain.md), root `CLAUDE.md`.
