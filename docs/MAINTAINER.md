# OPEN Mail — code maintainer handbook

## Source of truth and ownership

This repository contains the one mail/groupware application. The owner maintains original MIT-licensed code and has final authority over scope, dependency exceptions, merges and releases. No independent agents have been launched by creating these documents. Roles in docs/AGENT_WORKFORCE.md are work assignments for Codex sessions. Read AGENTS.md, ROADMAP.md, PHASE_GATES.md, QA.md, CODE_REVIEW.md and STATUS.md before picking a task. DEPENDENCIES.md is authoritative for system exception candidates and approvals; no implicit approval by listing.

## Maintainable layout

Keep one Rust package until measured complexity justifies local crates. Current src/lib.rs and src/main.rs provide a small inventory core and CLI. src/bin/desktop.rs is historical excluded prototype; keep it intact until explicit replacement decision. Proposed module paths: src/message_format/, src/mailbox/, src/index/, src/ui_model.rs, src/platform/, src/security/, src/sync/, src/submission/, src/rules/, src/contacts/, src/calendar/, src/tasks/. Create modules only when implementing their pass; no empty placeholder functionality. Keep tests and fixtures beside domain boundaries; do not include real user data. Store design decisions under docs/adr/ and evidence under evidence/.

Each module's maintainer note (module-level docs or local README) should include:
- Purpose, owned types, allowed callers and forbidden dependencies.
- Main entry points, invariants and error model.
- Storage format/schema version and recovery assumptions, if applicable.
- Supported RFC subset and known limitations.
- Exact test commands and fixture paths, resources/limits and relevant gate IDs.
- Security boundaries and approved native interfaces.
- How to extend safely, migration/rollback and unresolved defects.

Use human-readable comments explaining reasoning and domain semantics, not an agent's activity. Do not overabstract simple data structures. Prefer explicit state machines for long-running mail operations and deterministic pure functions for parsing/formatting. Keep native FFI minimal and outside core. Readable source and clear error messages are part of release acceptance.

## Daily development cycle

1. Inspect current branch, clean/dirty state, HEAD, gate register and previous evidence. Preserve user changes. Select one ready pass with approved dependencies; use a reviewable local branch unless maintainer directs otherwise.
2. Identify changed files, purpose, scope and tests before code. Implement in small coherent diffs. No unrelated formatting/rewrite; no speculative feature expansion.
3. Run preinstalled toolchain and offline build script, targeted tests and full pass gates; capture logs without secrets. Run with enforced network isolation; local loopback protocol tests separate from no-network build gate.
4. Request review using evidence/templates/REVIEW.md; log findings and fixes. Update docs/STATUS.md and docs/GATE_REGISTER.tsv at same commit as evidence. Mark unrun checks PENDING; do not record ACCEPTED prematurely.
5. Preserve previous accepted revision. Commit meaningful messages (build:, feat:, fix:, test:, docs:). Never force-push. Merge only reviewable, approved changes; rollback via reviewed revert or documented reversible migration, never destructive cleanup.

## Build and release

Pre-provision stable Rust/Cargo/rustfmt/Clippy, Python 3.9+ build-check utility and any explicitly approved platform/security packages on a Linux host. Record versions, ABI and security support. Do not install or fetch during offline build. Run sh scripts/check-offline.sh with clean cache and independently enforced isolation; record exit statuses. Later run desktop and local server tests only once those targets exist. A compiled binary is not a runtime or provider acceptance result.

Release only after P12; include exact git ref, compiler/linker, Cargo graph, native library/link inventory, license notices, checksums, SBOM, supported features and known limitations. Use locally provided packaging tools and distribution-approved security updates. No claims of reproducible binary identity unless independently compared. No auto-update that downloads or executes code without review; document approved update channel, signature/hash verification and recovery. Record package installation and removal on clean test host.

## Upgrade, recovery and incident notes

Document versioned mail metadata and migration before changing storage. Back up original files/metadata, test migration on synthetic copies, validate counts and byte equality, and test rollback or export/reimport. Never rewrite raw originals silently. Keep rollback path and failure evidence. If any issue risks data loss, secret disclosure or insecure transport, disable affected functionality, preserve sanitized diagnostics, notify maintainer and require fresh security/QA review. Never copy credentials or real emails into issue reports.

## Decision register

- D01: **RESOLVED for implementation** — GTK4 C ABI via repository-owned shim is approved for P02; package/ABI inventory is recorded in `docs/adr/0001-native-ui-gtk4-c-abi.md`. Desktop runtime, accessibility, keyboard and packaging qualification remain pending.
- D02: OpenSSL/trust store/keyring and optional HTTPS approval per DEPENDENCIES.md; no auth until P06 acceptance.
- D03: file store/schema and multi-process consistency design after P03.
- D04: record the exact toolchain and network-restricted runner as P01 evidence; P01 is accepted. A repository-hosted CI installation remains a separate operational follow-up and is not a gate prerequisite.
- D05: resource targets after measured baseline; no invented performance promises.
- D06: provider consent and feature scope after P08; no real account tests in public CI.

Maintenance handoff: accepted passes/evidence, current head, unresolved defects, dependency decisions, last verified build, rollback and next ready pass. No release or compliance assertion without evidence.
