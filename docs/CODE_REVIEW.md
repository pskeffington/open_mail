# Code review standards

Scope: original OPEN Mail code only. No dependency additions without explicit approved native exception; no upstream copying, generated third-party bindings or hidden source fetch. Use the current repo policy, not other projects' code. Reviewers must distinguish source inspection, compile/lint, executed tests, desktop observation and acceptance.

## Review workflow

1. Record reviewed base and head refs, scope/pass, changed paths, gate IDs, author and reviewer role. Inspect working tree and diff; avoid reviewing unrelated changes.
2. Confirm requirements, public RFC references, expected behavior and tests before approving implementation. Inspect Cargo.toml/lock, scripts, build flags and FFI changes.
3. Inspect logic and failure modes against checklist below. Identify findings with severity, path and line, reproducible example, impact and required remediation. Avoid cosmetic churn unless it improves long-term comprehension.
4. Run locally available tests independently and record actual commands/results. If unavailable, record blocker and PENDING. Re-run focused regressions after each fix and full gate before acceptance.
5. Review evidence and make ACCEPT, REQUEST CHANGES or PENDING REVIEW decision. No self-approval as independent reviewer. Maintainer controls merge/release; implementation agent cannot certify itself. Keep review notes outside private data.

## Engineering checklist

- **Maintainability:** small purposeful functions, meaningful names, understandable control flow and types; module responsibilities clear. Prefer ordinary Rust over elaborate macros or generic abstraction without demonstrated need. Avoid duplication of state/format rules. Public APIs document units, semantics, errors, limits, ownership and examples when helpful.
- **Comments:** document why, invariant, protocol assumption, ownership/lifetime, state transition, recovery or non-obvious edge case. Number major logical sections only when it helps navigation. No comments merely repeating syntax, no conversational agent narration, no promises of unimplemented behavior. Update stale comments with code.
- **Correctness:** checked arithmetic, explicit encoding/byte handling, no unchecked indexing on untrusted input, typed errors with context, bounded loops/allocations, cancellation/timeouts, explicit unsupported cases. Avoid unwrap/expect/panic in production paths except proven invariants documented and reviewed. Tests may use assertions.
- **Persistence:** immutable source mail, path containment/symlink races, no overwrite without deliberate confirmation, per-account IDs, atomic write and fsync/recovery, schema migrations and backup compatibility. Check directory and file permissions, partial errors and competing writers.
- **Mail semantics:** preserve envelope/header distinction, BCC privacy, canonical line endings, UIDVALIDITY and account scope, explicit send/recipient decisions, no blind retries after uncertain outcome, no unintended remote deletion. Check server inputs are bounded and untrusted.
- **Security:** approved system crypto and trust facilities only; fail closed; no custom TLS/PKI/keyring. FFI unsafe isolated with SAFETY rationale for each boundary, C ABI/ownership/thread/return-code review. No secret material in debug/logs/errors, config or args. No execution of mail contents, default external-resource loads, or hidden network calls.
- **UI:** classic menu/toolbar, independent folder/shortcut panels, bottom preview default; readable native UI, stable focus, keyboard and text scaling. Every enabled action meaningful, clear status/errors, destructive actions explicit and reversible where possible.
- **Quality:** deterministic fixtures and independent expected values, error/boundary/recovery tests, no flaky external dependencies, no deleting tests to get green checks. Regression fixes include tests where feasible. Document actual runtime and unresolved defects.
- **Lightweight operation:** justify each new module, native link and persistent format; measure before optimizing; avoid polling loops, excessive allocation, duplicate caches and unnecessary frameworks. Keep hot paths clear and indexed only where evidence supports it.
- **Release:** license/ABI inventory, supported scope, migration, rollback and actual tests. No unsupported security/compliance/provider claims.

## Initial source-inspection observations (baseline 4569dba)

These are review targets, not executed findings:
- src/lib.rs: inventory checks directory-entry type and later reads metadata; if extended to opening untrusted files, design for concurrent replacement/symlink races and bounded enumeration rather than assuming the initial check is sufficient. Current function only inventories.
- src/main.rs: read-only CLI and debug-formatted paths; preserve control-character-safe output. Test malformed arguments and missing directory independently.
- Cargo.lock: minimal authored lockfile; verify against actual Cargo. No build evidence yet.
- scripts/check-offline.sh: empty temporary cache and offline mode are useful but do not enforce process network isolation. Runner must provide that separately. Check preinstalled toolchain discovery with isolated CARGO_HOME; no rustup fetch. Graph check does not certify transitive native libraries or source provenance.
- src/bin/desktop.rs: excluded historical GTK Rust prototype; do not include it in active fmt/build claims or re-enable third-party bindings. Native adapter and runtime remain pending.

Do not label these observations as fixed or accepted until verified. See MAINTAINER.md for how to record follow-up decisions.
