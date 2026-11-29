# OPEN Mail — engineering execution gates

Scope: one lightweight, local-first Rust desktop mail/groupware client, with original Outlook 2000-inspired interaction. This document refines ROADMAP.md; the P01–P12 IDs and dependencies remain authoritative. No external application source, crates, repositories, build downloads or third-party CI actions. Only approved local platform/security facilities may be linked. No homemade crypto. Read DEPENDENCIES.md for exception boundaries. All tests use synthetic messages and isolated local servers until explicit live-account authorization.

## Gate control

Owner implements; reviewer inspects evidence independently; maintainer decides release and security exceptions. A second agent is not independent evidence unless it actually performs the review or test. If unavailable, mark review PENDING. Each pass produces a small reversible commit, tests and an evidence record at evidence/Pxx.md (or evidence/Pxx-<subpass>.md). Use REVIEW for completed source pending execution/review. ACCEPTED requires all required gate checks, no unresolved blocking findings and recorded acceptance. An approved exception to a noncritical check must be bounded and visible. Security, data integrity, actual runtime and dependency-policy gates cannot be waived by an implementation agent. No real mail, secrets or private keys in evidence.

Before every pass inspect HEAD, branch, working tree and accepted prerequisites; read AGENTS.md and the relevant methods/standards. Record the exact baseline. Plan one independently verifiable change. On failure, retain evidence, stop promotion, preserve accepted state and revert only the failing change if needed. Never discard unrelated work. All implementation pass states remain as recorded in docs/STATUS.md and docs/GATE_REGISTER.tsv.

## P01 — Offline build foundation

Owner: platform. Reviewer: QA. Entry: current CLI source and dependency policy; preinstalled rustc, cargo, rustfmt, Clippy and Python 3.9+ build-test utility. No toolchain download during test.
1. Inspect Cargo targets and lockfile; verify actual toolchain and record/pin a version that can be provisioned locally. Repair only local formatting/compiler/lockfile failures. Keep excluded GTK reference excluded.
2. Run sh scripts/check-offline.sh in an empty-cache environment. Repeat in an explicitly network-isolated runner with a pre-provisioned toolchain. Record how isolation is enforced; offline flags alone are not network isolation.
3. Inspect Cargo metadata and lockfile for external or escaping path dependencies. Review scripts, env, build.rs if present, linker inputs and native libs; fail if undeclared network/source access. Run synthetic fixture inventory, missing directory and non-EML regression checks.
4. Record baseline release size, linked libs and CLI RSS/time on named hardware when available. Add self-hosted/local CI entry only after runner exists; do not download actions, dependencies or containers.
Deliver: verified Cargo.lock/toolchain configuration, build evidence and repeatable local script. Gate: fmt, Clippy -D warnings, locked builds/tests and actual CLI inventory pass; dependency graph local only; observed network isolation. No desktop acceptance implied. Status ACCEPTED at the revision identified in `evidence/P01-maintainer-acceptance.md`; see current STATUS and gate register.

## P02 — Native desktop platform and UI

Owner: desktop. Entry: P01 accepted and explicit platform ABI decision. GTK4 system C ABI is approved for P02 implementation only under `docs/DEPENDENCIES.md` and `docs/adr/0001-native-ui-gtk4-c-abi.md`; runtime and accessibility acceptance remain separate. Preserve excluded src/bin/desktop.rs as historical reference. Do not re-enable gtk-rs. Split P02a ABI decision/probe, P02b safe adapter, P02c UI shell if useful.
1. Compare installed local native facilities for windowing, rendering, text, clipboard, accessibility and input. Inventory ABI, transitive libraries and license; record ADR and approvals. Use a small original C shim only if justified; isolate unsafe FFI and validate lifetime/thread contracts.
2. Create UI-model types and native desktop target; implement compact menus/toolbar, independent shortcut/folder panels, dense message table, default bottom preview, alternate right/hidden and independent reader. Use synthetic data. Disable unsupported commands.
3. Exercise resize, focus, keyboard navigation, text scaling and screen-reader behavior on actual Linux; check no network. Keep native layout separate from domain state.
Deliver: src/ui_model.rs, src/platform/ and active desktop target (paths may be refined via ADR), screenshot/interaction log, dependency inventory. Gate: real launch and UI-01/02/03/05 applicable checks in UI_OUTLOOK2000.md, no crashes or inert enabled controls, ABI review and no unapproved library. If platform approval unavailable, block P02 but continue independent P03 after P01.

## P03 — Message format and MIME

Owner: parser. Entry: P01. Implement from published RFC specifications, not upstream source. Split P03a bounded header/plain body parser, P03b transfer encoding/Unicode, P03c nested multipart and attachments.
1. Define byte, line, header, decoded part and nesting limits, explicit unsupported/error states and deterministic behavior. Do not use lossy conversion to hide corruption. Preserve immutable raw bytes.
2. Parse folded/duplicate headers, CRLF and documented local LF policy, plain text, base64 and quoted-printable; decode encoded-word/charsets only for supported subset. Add bounded multipart boundaries/parameter handling, attachment metadata and inert text preview.
3. Build independent hand-authored fixtures for expected headers, bytes, decoding and malicious/malformed input. Do not execute HTML, macros, external resources or attachments.
Deliver: src/message_format/ and tests/message_format.rs, fixture manifest, format support table. Gate: exact expected decoded bytes and header semantics; invalid encoding/boundaries/limits terminate safely without panic, uncontrolled allocation or network. Unknown encodings clearly surfaced. No claim of full MIME conformance.

## P04 — Durable local mailbox

Owner: storage. Entry: P03 accepted. Use repository-local filesystem design first; no new database dependency. Define per-account isolation, stable opaque IDs, immutable originals, versioned metadata, reversible folder/flag operations and rebuildable index.
1. Implement safe local import/export, non-overwriting create and atomic metadata publication; document fsync and crash consistency, symlink/path containment and multi-process access assumptions. Avoid using Message-ID as sole identity.
2. Implement folder, read/unread/flag and search indexes, explicit backup/restore and migration. Test interrupted write, full disk or injected I/O errors, malformed metadata, collisions, duplicate IDs, permission errors, account boundary and corruption recovery.
3. Measure representative 100/1,000/10,000 synthetic messages. Sizes are proposed benchmark fixtures, not latency requirements.
Deliver: src/mailbox/, src/index/, tests/mailbox.rs, documented storage format and recovery commands. Gate: byte-exact EML round trip, no silent overwrite or cross-account disclosure, predictable rollback/recovery, rebuilt index matches metadata. Cache plaintext limitation must be documented. No encrypted-storage claim without evidence.

## P05 — Offline office workflow

Owner: desktop with storage. Entry: P02 and P04. Implement actual local inbox navigation, sortable sender/subject/date/status columns, search, preview and AutoPreview; separate reader and compose window; edit/save/reopen drafts; explicit attachment save; reversible local archive/trash. Outbox must not send over network; sending disabled until P08.
Deliver: native UI integration and tests/local_workflow.rs, interaction recording with synthetic mail. Gate: complete receive-import/read/search/reply-draft/export/archive/restore flow offline, restart with drafts/folder state intact, keyboard/accessibility and safe attachment path tests. No broken enabled action, no remote resource fetch, no network transport.

## P06 — Cryptographic and credential boundary

Owner: security. Reviewer: independent security reviewer. Entry: P01, explicit approval for each native system facility used; see SEC register. Keep actual network providers out of tests. Split P06a ABI and trust policy, P06b TLS, P06c keyring, P06d OAuth fake-provider workflow.
1. Record system libssl/libcrypto and CA store versions, approved ABI and support lifecycle. Qualify tiny safe Rust wrappers for CSPRNG, SHA-256/PKCE and TLS. No custom crypto; no use of predictable randomness for security.
2. Isolated TLS loopback fixtures verify accepted trust and hostname, rejection of unknown CA, wrong host, expired cert, disallowed protocol, truncation/timeout and certificate failure. No credentials sent until secure transport validated.
3. Approved OS keyring adapter: create/read/rotate/remove scoped dummy credential, unavailable/locked fails closed; no plaintext fallback or token leakage. Browser-based OAuth with state and PKCE; exact redirect/account binding, consent denial, replay and token errors using fake server. HTTPS adapter must be separately approved; provider registration is not part of fake-provider success.
Deliver: src/security/, native adapter if approved, security tests, reviewed exception/ABI decision. Gate: known-answer vectors and independent security review; all negative security cases fail closed; no tokens in logs/config/args; no real provider access. If unavailable, block P06 and all live transport; do not weaken policy.

## P07 — IMAP synchronization

Owner: protocol. Entry: P05/P06. Implement bounded response parser/state machine, tagged/untagged/continuation and literal handling, capability checks, UID/UIDVALIDITY semantics, folders, flag changes, reconnect, cancellation, checkpoint and explicit conflict behavior. Start read-only with isolated synthetic IMAP server, then qualify user-authorized reversible changes; no automatic expunge or deletion. Never interpret stale UIDs as current.
Deliver: src/sync/, local fixture server and tests/imap.rs, state diagram and support matrix. Gate: valid/invalid transcripts, oversized literals, fragmented IO, disconnect/restart, UIDVALIDITY change and duplicate Message-ID cases; no lost/duplicated/cross-account messages; authentication rejected on invalid TLS. Test only local accounts.

## P08 — SMTP and durable outbox

Owner: protocol. Entry: P07. Implement envelope vs header separation, recipient parsing and validation, submission capabilities, line framing and dot-stuffing, explicit user authorization, durable draft/outbox revision and send outcome. Reject header/command injection. Ensure BCC envelope recipients are not exposed in transmitted headers. Distinguish accepted, failed and uncertain; if DATA acknowledgement lost, no blind retry. SMTP acceptance is not proof of delivery.
Deliver: src/submission/, tests/smtp.rs, local fixture server and outbox state documentation. Gate: local successful submission, partial recipient refusal, temporary/permanent failure, interrupted send, ambiguous acceptance/restart, BCC and duplicate-send tests; secure transport required; no unsolicited transmissions. No external recipient or real mail in CI.

## P09 — Provider qualification

Owner: integration. Entry: P08, approved OAuth/HTTPS and provider policy/consent. Verify generic IMAP/SMTP first, then separate Gmail, Exchange or other documented adapters as applicable. Scope each test to authorized account and recipient; use dummy mail. No credential capture or provider bypass; no unsupported proprietary protocol claim.
Deliver: per-provider matrix with feature scope, auth method, limits, test date/version, redacted result and disconnect/revoke instructions. Gate: each marked-supported provider has witnessed authorized send/receive, sync, authentication renewal and recovery; unsupported providers clearly labeled. A generic protocol pass does not prove provider compatibility. If no authorized account, defer individual provider evidence.

## P10 — Rules and archives

Owner: storage. Entry: P05/P07. Implement ordered local conditions/actions/exceptions, dry run and clear scope. Rules can classify, label or move only with documented policy; no code execution, auto-send or irreversible default deletion. Add local archive retention with opt-in preview, export/restore and recovery. Distinguish server changes from local organization.
Deliver: src/rules/, local archive format and tests/rules.rs. Gate: known rule ordering and exceptions, repeated execution idempotence where applicable, scoped folder moves, malformed rules rejected, archive/restore byte equality; never infer permission to delete remote mail.

## P11 — Contacts, calendar and tasks

Owner: groupware. Entry: P09. Build local contacts, groups, calendar and tasks; bounded vCard/ICS parsing/export; explicit timezone semantics, recurrence subset and unsupported properties. Optional approved server adapters only after local workflow passes. No hidden invitations or updates. Split into separate feature subpasses.
Deliver: src/contacts/, src/calendar/, src/tasks/, fixtures and interchange support matrix. Gate: round-trip known fixtures, duplicate/conflict cases, timezone/all-day/recurrence tests, explicit consent for invitations; report unsupported features. May be deferred from R1.

## P12 — Release and maintainer handoff

Owner: release. Entry: P09/P10; P11 only for advertised groupware features. Build clean offline release on qualified Linux; inventory system ABI/dependencies and licenses; generate artifact checksum/SBOM; verify install/uninstall, backup/recovery, accessibility, resource budgets and documented user workflows. Compare repeatable tasks to Thunderbird without claiming superiority absent measurements. Package only verified features.
Deliver: release artifacts, versioned user/build instructions, known limitations, migration/rollback guide and acceptance record. Gate: all shipped requirements trace to passed checks and independent reviews; no critical/high unresolved security/data-loss defects; offline build reproducible; actual Linux desktop and approved provider tests for advertised functions. Maintainer signs off. No unsupported compliance or feature-equivalence claims.
