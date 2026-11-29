# Quality assurance and regression contract

Use this with PHASE_GATES.md, UI_OUTLOOK2000.md and DEPENDENCIES.md. QA means quality assurance; Q/A below also supplies reviewer questions and expected evidence. Tests are first-party and local; no external runners/actions/fixtures downloaded. All statuses initially PENDING unless an evidence record contains the observed result. A test listed here is a requirement, not an executed test.

| QA ID | Pass | Test | Acceptance / evidence |
|---|---|---|---|
| QA-001 | P01 | Locked offline build with empty Cargo cache | metadata local-only, fmt/Clippy/build/test/CLI exit 0; network isolation independently observed |
| QA-002 | P01 | Dependency and source provenance | no registry/git/outside path packages or downloads; approved native inventory only |
| QA-003 | P01 | CLI inventory regression | exact synthetic file count and paths; missing dir error; symlink/non-EML excluded |
| QA-004 | P02 | Classic desktop shell | actual Linux launch, toggle independently, bottom/right/hidden preview, resize, reader, keyboard |
| QA-005 | P02,P05 | Accessible interaction | focus, labels, keyboard-only workflow, scaling and screen-reader results recorded |
| QA-006 | P03 | Header and encoding correctness | expected bytes and values match fixtures; supported/unsupported scope recorded |
| QA-007 | P03 | Hostile/truncated MIME | bounded size/depth/parts; no panic, unbounded allocation, execution or network |
| QA-008 | P04 | Data integrity | original raw bytes round trip; per-account separation; collisions do not overwrite |
| QA-009 | P04 | Recovery and permissions | interrupted write/IO error/metadata corruption; restore succeeds; path/symlink attacks rejected |
| QA-010 | P04 | Search and folder semantics | rebuild index matches source; deterministic ordering, read/unread and move behavior |
| QA-011 | P05 | Offline user workflow | import/read/search/draft/save/reopen/archive/restore; no network activity |
| QA-012 | P05 | Attachment/HTML safety | safe names, no traversal/overwrite/auto-open; plain or inert display; remote content blocked |
| QA-013 | P06 | Crypto API correctness | independently specified known-answer vectors; random API failures propagate; no custom primitives |
| QA-014 | P06 | TLS identity and policy | trusted host succeeds; wrong host, unknown CA, expired cert and downgrade fail closed |
| QA-015 | P06 | Credential persistence | dummy token scoped/rotated/revoked; locked/unavailable keyring fails closed; no plaintext fallback |
| QA-016 | P06 | OAuth negative cases | local fake provider; consent denial, invalid state/redirect, replay, malformed/expired token rejected |
| QA-017 | P07 | IMAP parser and state | tagged/literal/fragments/limits; cancellation, disconnect, reconnect and UIDVALIDITY |
| QA-018 | P07 | Sync integrity | no lost/duplicated mail or account crossover; no automatic expunge; stale identifiers rejected |
| QA-019 | P08 | SMTP semantics | envelope vs headers, BCC, dot-stuffing, injection rejection and response classification |
| QA-020 | P08 | Outbox recovery | explicit send; partial recipient errors; uncertain DATA outcome preserved; no blind retry |
| QA-021 | P09 | Provider-specific exercise | actual authorized test account, documented auth/scope/send/receive/revoke; no secrets in logs |
| QA-022 | P10 | Rule correctness | ordered predicates, exceptions, dry-run, repeated execution, no unauthorized actions |
| QA-023 | P10 | Archive and restore | original byte equality and reversible metadata; retention consent and preview |
| QA-024 | P11 | Groupware interchange | contacts/calendar/tasks fixtures, duplicate, recurrence/timezone/conflict handling |
| QA-025 | P12 | Release lifecycle | clean local install/uninstall, offline launch, recovery and reproducible artifact checksums |
| QA-026 | P12 | Resource baseline | binary size, linked libs, startup, RSS, search/import measurements; compare same conditions |
| QA-027 | P12 | Human review | approved security, accessibility and maintainer review for shipped scope |
| QA-028 | All | Regression and provenance | every defect fix adds deterministic test when feasible; exact ref and failure evidence |

## Test layout and execution

- Unit tests adjacent to pure domain logic; integration tests under tests/; original synthetic data under fixtures/; document fixture generator, expected outcomes, bounds and checksums. Use dummy example addresses, no scraped/private mail or reusable test private keys.
- Use repository-owned local fake servers with loopback-only binds, ephemeral ports, deterministic transcripts, explicit deadlines and cleanup. Test isolated protocol framing before network integration. Never bind public interfaces in QA.
- Use fixed seeds or deterministic exhaustive boundary cases for parser/property tests; record seed/case on failure. Avoid third-party fuzzing dependencies. Introduce fuzz harness only with locally provisioned approved tooling. Never use production accounts in automated tests.
- Simulate I/O faults via repository-local interfaces, not real destructive actions on user mailboxes. Test temp directories and copy fixtures. No test may read the user's actual home mail store or keyring by default.
- Build/test host utilities are not app dependencies; record them. Run sh scripts/check-offline.sh first, then feature-specific commands documented by implementation passes, then verify actual desktop runtime with a local Linux session. Network isolation is independently required for offline tests. Log commands, exit statuses and exact versions. Mark unavailable checks PENDING, not PASS.
- Performance fixtures: deterministic 100, 1,000, 10,000 messages plus a documented large/attachment case. Capture input size, host/OS, build profile, warm/cold state, repetitions, median/range and peak/idle RSS. Establish baselines before setting budgets; do not invent measured limits. Resource regression thresholds require maintainer approval. Limits on parser sizes/depth are explicit safety limits, not benchmark results.

## Q/A for each review

| Question | Evidence expected |
|---|---|
| Is the pass actually ready? | Accepted prerequisites and explicit exceptions |
| Is every action local and in-house? | Cargo metadata, diff, link inventory, isolated build log |
| Does it preserve mail and identity? | Byte fixtures, recovery, account isolation and error tests |
| What happens when input or connection fails? | Negative tests, timeouts, limits, no silent fallback |
| Is the old Outlook workflow retained? | Actual interaction log, screenshot and UI spec mapping |
| Are security APIs approved and verified? | Exception approval, ABI inventory, negative security tests |
| Can a human maintain the code? | Clear comments, readable module boundaries, tests, review notes |
| Did it really run? | Actual commands, outputs, environment and commit; otherwise PENDING |
| Can it be reverted or recovered? | Rollback procedure, backup/restore and defect record |
| Can it ship? | No blocking findings, independent review and maintainer acceptance |

Severity: BLOCKER (data loss, credential exposure, unsafe transport, policy violation, unbuildable or invalid acceptance); HIGH (serious incorrect behavior/security/usability with no safe workaround); MEDIUM (bounded defect with workaround); LOW (minor maintainability/visual issue). Blocker/high findings within shipped scope stop promotion. Accepted deferrals require owner, bounded scope, rationale and visible limitation. Review record: evidence/templates/PASS.md and evidence/templates/REVIEW.md.
