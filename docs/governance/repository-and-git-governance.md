# Repository and Git governance

**Source:** PL-GOV-001 v1.0 (proposed governance baseline), PL-PD-001 and PL-DOC-002. **Status:** recommended policy; GitHub settings and branch protection remain unverified. The active remote is `https://github.com/bremin184/peerlink.git`; the active working branch is `feat/pl-imp-004-local-discovery-transport`. See [Project handoff](../implementation/PROJECT-HANDOVER.md) for the current commit, remote synchronization and milestone status.

## Ownership, visibility and scope

PL-GOV-001 and PL-DOC-002 confirm the plan for one private GitHub monorepo. The repository owner controls visibility, collaborators, branch rules, Actions permissions/secrets, licensing, releases and publication. Keep app hosts, Rust engine/crates, protocol schemas, features, tests, docs and tools together while maintaining component boundaries. The local repository has been initialized by the owner; do not alter remote settings or publish without explicit authorization.

The owner decides licensing. Until then keep the project private, add no license by assumption and review dependency licenses/attributions before adoption or distribution.

## Branch and commit policy

`main` is the stable, reviewed branch. Work on task branches using lowercase kebab-case descriptions:

| Work | Prefix | Example |
|---|---|---|
| Documentation | `docs/` | `docs/agent-handoff-policy` |
| Feature | `feat/` | `feat/local-device-discovery` |
| Fix | `fix/` | `fix/transfer-resume-state` |
| Refactor | `refactor/` | `refactor/session-lifecycle` |
| Tests | `test/` | `test/protocol-compatibility` |
| Build/tooling | `build/` | `build/android-ci-matrix` |

Branch lifespan is one task; rebase/merge from `main` only as needed and never rewrite shared remote history. Delete local task branches after integration only if their work is preserved. Remote deletion is owner-controlled.

Use Conventional Commits (`type(scope): imperative summary`) for focused local commits, e.g. `docs(governance): define agent handoff`. Allowed types include docs, feat, fix, refactor, test, build, ci and chore. Reference requirement/task ID in PR or body where practical. A commit contains one coherent change; do not include unrelated user modifications.

## Milestone synchronization

After each completed and validated milestone, promptly separate its changes, inspect the staged diff, create a focused commit and push it to the existing authorized feature branch. Do not accumulate several completed milestones in one large uncommitted worktree. Before starting a new milestone, inspect `git status --short --branch`, fetch the remote and verify that the working branch is synchronized with its remote tracking branch. After validation, never push incomplete, failing, mixed, unrelated or unreviewed changes. After pushing, verify that local `HEAD` and the remote tracking branch point to the same commit. If a push is rejected because the remote advanced, fetch and reconcile only by a normal fast-forward or carefully reviewed integration; never force-push or rewrite published history. Keep the worktree clean between completed milestones whenever practical. If a milestone cannot safely be pushed, record why and report the divergence risk before beginning another milestone.

## Pull requests and stable branch

All changes enter `main` through PR. PR includes purpose, requirement IDs, relevant ADR, summary, validation commands/results, limitations, security/privacy impact, migration/protocol compatibility and screenshots/log excerpts when helpful (redacted). Reviewers inspect scope, architecture boundaries, tests, secrets and docs. Owner approves and merges. Claude/agents do not push, merge, bypass checks or approve on behalf of owner. Require green checks, at least one owner-approved review and resolved conversations before merge. Protect `main` from direct pushes and force-pushes; owner configures exact GitHub rule and bypass exceptions. For a solo repo, owner review remains the approval gate.

## Agent command chain

Before work: `git status --short --branch`, `git branch --show-current`, inspect recent history and relevant files. Preserve pre-existing user changes; do not clean/reset them. Create/switch task branch only if the folder is already a Git repo and work is assigned. During work: edit only assigned scope; run relevant validation; inspect `git diff --check`, `git diff --stat`, and `git diff`; confirm no credentials/artifacts. Prepare focused commits only when authorized by task. Report branch/commit, exact checks and outcomes. Remote push requires one-task explicit owner approval; approval must identify branch and destination. No remote mutation otherwise.

Exact handoff commands and agent-to-agent transfer are in [agent handoff and command chain](agent-handoff-and-command-chain.md).

## Automated agent permissions

Agents may inspect, edit within scope, create local task branches, run validation, prepare local commits and draft PR descriptions. They must not expose credentials, commit secrets, bypass checks, silently change approved architecture or claim an operation succeeded without evidence. Approval required for remote pushes, merges, repo settings/permissions/visibility, remote branch deletion, force-push, release/publication and licensing changes. Approval for one operation is not standing permission.

## Backup and recovery

GitHub is not the sole backup for uncommitted work. Keep local changes committed or securely backed up before device migration; never copy secrets. Owner enables GitHub repository backup/retention appropriate to private project value and verifies restore periodically. Recovery procedure: preserve local clone and object database, clone from remote if available, verify default branch and commit hashes, restore owner-managed settings from recorded configuration, rotate credentials if exposure is suspected. Backup schedule, retention, encryption and restore owner are open decisions.

## Related

[Claude Code policy](claude-code-operating-policy.md), [handoff procedure](agent-handoff-and-command-chain.md), [CI/CD](ci-cd-and-release-governance.md), PL-GOV-001 §§2–6.
