# Agent handoff and command chain

## Purpose

This procedure transfers a task between Claude Code sessions or other project agents without losing authority, decisions, work state or validation evidence. The project owner remains the decision authority; a receiving agent inherits task scope, not new permissions. Handoff is a controlled continuation, not an implicit commit, push or approval.

## Roles and chain of authority

```mermaid
flowchart LR
 O[Repository owner: scope, decisions, remote approval] --> A[Assigning agent: inspect, plan, define handoff]
 A --> W[Working agent: scoped edits and validation]
 W --> H[Handoff record: state, diff, decisions, checks]
 H --> R[Receiving agent: verify state, continue within scope]
 R --> O2[Owner review: approve decisions, push, merge, release]
```

The owner assigns scope and resolves product/architecture decisions. The assigning agent identifies authoritative docs, files and acceptance criteria. The working agent performs a bounded task and records evidence. The receiving agent independently checks current status and handoff claims before editing. Only the owner approves reserved actions. A peer agent cannot grant repository-owner authority.

## Handoff triggers

Use this procedure when work changes agent/session, context is nearing a limit, task pauses, a blocker needs specialist review, or a milestone completes. For a same-agent context continuation, use the same concise record so the work is reproducible.

## Required handoff record

Create a Markdown handoff note in the task/workspace or provide it in the receiving task prompt. Do not place credentials or private user data in it. Include:

1. **Task and owner intent:** task ID, outcome, explicit scope and non-goals.
2. **Authority:** product/architecture docs and approved ADRs; proposed decisions and approvals still needed.
3. **Workspace:** absolute path, repo/remote identity if known (never token), current branch/commit, dirty status.
4. **Changes:** files changed and purpose; user-owned pre-existing modifications; staged/unstaged/untracked state.
5. **Work completed:** decisions, interfaces, implementation/documentation state and references.
6. **Validation evidence:** exact command, working directory, exit code/result, and what remains unverified. Distinguish not run from failed.
7. **Open items:** blockers, risks, assumptions, next action in priority order.
8. **Permissions:** actions explicitly authorized; reserved actions still requiring owner approval. Do not infer push/merge approval from handoff.

## Command chain

The following commands are examples for an existing Git clone. Do not run them automatically if the directory is not a Git repository or if they would disturb user changes. Do not run `reset`, `clean`, forced checkout, cherry-pick or rebase on another agent's work without explicit task direction.

Normal chain: **owner assignment → incoming state check → task branch → scoped work → validation → diff review → optional local commit → handoff/owner review → owner-authorized remote action**. Stop if the branch contains unrelated work, a required decision is missing, or state differs from the handoff.

### Start and finish a local task

```powershell
# Start only in an existing clone after confirming current work is safe
git status --short --branch
git switch -c docs/<short-task-name>

# Finish: inspect exact scope before staging
git status --short
git diff --check
git diff --stat
git diff

# Optional local commit, only when task permits; stage named paths, not `.`
git add -- docs/governance/<named-file>.md
git diff --cached --check
git diff --cached
git commit -m "docs(governance): describe <task>"
git status --short --branch
git rev-parse HEAD
```

Replace branch prefix and commit scope to match the task. Never stage all files blindly. If no Git repository exists, do not run `git init` without owner instruction; hand off the reviewed files and note that repository initialization remains pending.

### Outgoing agent

```powershell
git status --short --branch
git branch --show-current
git rev-parse HEAD
git diff --stat
git diff --check
git diff
git log -5 --oneline --decorate
```

Capture untracked files separately (`git status` lists them; inspect only task files). If changes are committed, include commit hashes and summaries. If work is intentionally uncommitted, leave it intact and tell the receiver; do not commit merely to simplify transfer unless task instructions permit. If receiver shares the same workspace, provide task/branch and handoff record; receiver verifies the same dirty tree before writing. If moving between machines, use the approved secure Git remote/worktree transfer only after owner authorizes the required push; never send a zip containing credentials or local secrets.

### Incoming agent

```powershell
git status --short --branch
git branch --show-current
git rev-parse HEAD
git log -5 --oneline --decorate
```

Compare these results with the handoff. Inspect relevant docs and diff before changing anything. Confirm that the branch and dirty work match. If mismatch exists, stop and report; do not overwrite or assume another state. Re-run relevant checks if environment or dependencies may differ. Continue only within inherited assignment scope.

## Handoff acceptance and closure

Receiving agent acknowledges: state verified, scope understood, protected decisions respected, and next action selected. At completion it produces a new handoff/final report, including exact evidence and whether changes remain local, are committed, or are awaiting owner approval. Only owner may designate a milestone accepted. A task is not “transferred” merely because a prompt was sent; the receiver must confirm workspace access and state.

## Conflict and recovery

If two agents edited the same file or branch, stop writes, capture both diffs/commit IDs, identify ownership and ask the owner/assigner to select integration order. Do not force-push or discard one version. If a working tree is unavailable, restore from the authoritative clone/approved remote and verify commit hashes. If a secret may have crossed the handoff boundary, stop sharing, notify owner without echoing it, and follow credential rotation policy.

## Related

[Repository/Git governance](repository-and-git-governance.md), [agent permissions](claude-code-operating-policy.md), [roadmap](../engineering/implementation-roadmap.md).
