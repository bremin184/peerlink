# PL-SEC-001-REMEDIATION-PLAN — Readiness report

**Date:** 2026-12-08
**Result:** Planning package prepared for owner and qualified independent-reviewer approval. No finding is closed; no security gate is passed.

## Baseline inspected

- Active branch: `feat/pl-imp-004-local-discovery-transport`.
- HEAD at start: `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`.
- Working tree was already dirty at start. The existing PL-IMP-004 implementation and documentation edits were preserved.
- PL-SEC-001 review branch: `security/pl-sec-001-independent-review`, specified commit `026ee85d64758362f6114c8ab8c8b7e444af4acc`, dated 2026-12-01. This commit exists locally and remotely but is not an ancestor of the active feature branch. The package was inspected read-only with `git show`; no checkout, cherry-pick or merge was performed.
- Both local and `origin` refs for the review branch point to the specified commit. `git log` and `git diff` show no later commits or security-document changes on that branch, so this is the latest authoritative review package.
- Review code/docs baseline: `06034bbf065dd1a944429331f79cc2daa4980927`.

The source package identifies itself as an internal adversarial self-assessment. It explicitly says the author was not independent, no qualified external reviewer was engaged, and the report is not a cryptographic audit or approval. It records zero established Critical findings, four High, five Medium, and ten open owner decisions. Zero established Critical findings is not a security pass.

## Finding disposition

All nine finding IDs were reviewed against the original register and preserved at their original severity:

- **High, blocking:** PLSEC-001 transcript; PLSEC-002 TLS mutual identity/resumption; PLSEC-003 durable trust completion/recovery; PLSEC-004 default-deny operation authorization.
- **Medium:** PLSEC-005 aggregate SAS retries; PLSEC-006 QR/time/endpoint bounds; PLSEC-007 signature interoperability; PLSEC-008 trust/grant tampering and rollback; PLSEC-009 identity cloning/replacement.

Each remains OPEN and valid as a design/evidence gap. The detailed disposition states affected property, cause, implementation block, proposed remediation, components/docs, tests, dependencies and owner decisions in [finding triage](PL-SEC-001-finding-triage.md). No original finding was downgraded or represented as a confirmed production exploit.

## Current project boundary

Current PL-IMP-004 provides unauthenticated discovery candidates and a bounded TCP probe/ack. It does not establish device identity, trust, authentication, authorization or a secure session. Current core interfaces for verification, trust lookup and authorization are not production implementations; the identity test verifier rejects all proofs. PL-IMP-004 does not close PL-SEC-001.

## Deliverables

1. [Remediation plan](PL-SEC-001-remediation-plan.md): target architecture, alternatives/trade-offs, dependency graph, work packages RP-00 through RP-07, test/acceptance gates, desktop-test limits and eventual Android device evidence.
2. [Finding triage](PL-SEC-001-finding-triage.md): all nine original findings in detail.
3. [Current planning acceptance matrix](PL-SEC-001-security-acceptance-matrix.md): each property remains explicitly not accepted; original review matrix untouched at its commit.
4. Dependency diagram: Mermaid graph in the remediation plan.
5. This report: owner decisions and recommended next milestone.

## Owner decisions and remaining security gate

OD-001 through OD-010 were approved by the project owner on 2026-12-08 and are recorded in the [current owner decision register](PL-SEC-001-owner-decisions.md). The OPEN labels in the historical register at the PL-SEC-001 review commit are historical. The approved decisions are policy direction only: they do not close any finding, implement the profile, or pass security acceptance. All nine PL-SEC-001 findings remain OPEN, and the qualified independent written review required by OD-001 remains outstanding.

## Blocking findings and sequence

The four High findings block any production pairing/trusted-session work; PLSEC-004 blocks all sensitive operations. The Medium findings must be resolved in the normative profile and implementation evidence before the associated bootstrap, retry, provider, storage and recovery behavior is accepted. The plan orders work as owner/reviewer gate → normative profile → transcript/parser → keys/TLS → trust recovery → authorization, with abuse limits/platform lifecycle integrated before cross-platform validation and independent reassessment.

**Recommended next milestone:** obtain a qualified independent written security review of the PL-SEC-002 profile and review package, then address the reviewer’s findings and update the acceptance matrix. Production pairing, authentication, trust and authorization remain blocked until the required independent review and follow-up acceptance are complete. Any later implementation milestone requires its own authorization; no implementation is authorized by this planning package.

## Android and test evidence boundaries

No Android runtime was required or attempted for this planning assignment. Rust unit/property tests, shared protocol vectors, desktop Rustls integration, static analysis and Windows CNG tests can validate useful properties before device access. None establishes Android Keystore hardware assurance or Android lifecycle/permission behavior. The eventual Android matrix must include named API 29+ devices and test provider class, key invalidation/restore, signature interoperability, app lifecycle, local-network permissions and NsdManager behavior. Cross-device Windows–Android authentication requires real device/LAN evidence.

## Validation and final Git state

Read-only baseline commands and results:

| Command | Result |
|---|---|
| `git show -s --format='commit=%H%nsubject=%s%ndate=%cI' 026ee85d64758362f6114c8ab8c8b7e444af4acc` | Confirmed the requested review commit and date `2026-12-01T17:07:11+03:00`. |
| `git ls-tree -r --name-only 026ee85d64758362f6114c8ab8c8b7e444af4acc` | Confirmed the original report, findings, owner decisions, state model, acceptance matrix and supporting security docs exist at that revision. |
| `git rev-parse security/pl-sec-001-independent-review`; `git rev-parse origin/security/pl-sec-001-independent-review` | Both returned `026ee85d64758362f6114c8ab8c8b7e444af4acc`. |
| `git diff --stat 026ee85d64758362f6114c8ab8c8b7e444af4acc..security/pl-sec-001-independent-review -- docs/security`; `git log --oneline 026ee85d64758362f6114c8ab8c8b7e444af4acc..security/pl-sec-001-independent-review -- docs/security` | No output: no later security document edits/commits on the review branch. |
| `git merge-base --is-ancestor 026ee85d64758362f6114c8ab8c8b7e444af4acc HEAD` | Exit code 1: review package commit is not an ancestor of the active feature branch. |

Documentation-only checks executed for this task:

| Command | Result |
|---|---|
| `python tools/check_doc_links.py` | Passed; all local Markdown and protocol-schema links resolve. |
| `git diff --check` | Passed; no whitespace errors. Git displayed existing LF-to-CRLF working-copy notices for inherited modified files. |

Final `git status --short --branch`:

```text
## feat/pl-imp-004-local-discovery-transport
 M docs/audits/PL-IMP-004-implementation-report.md
 M docs/connectivity/local-discovery-implementation.md
 M docs/engineering/PL-IMP-004-device-validation-procedure.md
 M docs/engineering/PL-IMP-004-validation-matrix.md
 M docs/governance/development-environment.md
 M engine/crates/peerlink-engine/src/bin/peerlink-dev.rs
 M engine/crates/peerlink-engine/src/local_network.rs
 M engine/crates/peerlink-engine/src/mdns_discovery.rs
 M poc/android-keystore/app/src/main/java/com/peerlink/cryptopoc/LocalDiscoveryAdapter.kt
?? docs/audits/PL-IMP-004-DIAG-investigation-report.md
?? docs/audits/PL-IMP-004-DOC-CONSOLIDATION-report.md
?? docs/security/PL-SEC-001-finding-triage.md
?? docs/security/PL-SEC-001-remediation-plan.md
?? docs/security/PL-SEC-001-remediation-readiness-report.md
?? docs/security/PL-SEC-001-security-acceptance-matrix.md
?? poc/android-keystore/app/src/androidTest/java/com/peerlink/cryptopoc/LocalDiscoveryAdapterTest.kt
```

`git rev-parse HEAD` remains `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`. No implementation code, PL-IMP-004 source, canonical protocol schema or original independent-review document was edited. The pre-existing dirty changes were preserved. No commit, push, merge or branch operation was performed.
