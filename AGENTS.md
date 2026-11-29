# Codex — OPEN Mail only

Read README.md, ROADMAP.md, docs/DEPENDENCIES.md, docs/UI_OUTLOOK2000.md, docs/ARCHITECTURE.md, docs/REFERENCES.md and docs/STATUS.md. Outlook 2000 is the native interaction reference; do not reproduce proprietary assets. This is a single mail/groupware application.

## Nonnegotiable dependency policy

Build all application logic in this repository, in-house and lightweight. No external repositories, crates.io packages, git dependencies, third-party vendoring, external path crates, submodules or downloads in build scripts. Cargo offline mode is mandatory. Use only repository-owned code and standard Rust for core. Native OS interfaces are separate, documented exceptions: review docs/DEPENDENCIES.md before adding any. No crypto/TLS/keyring reimplementation; no authenticated networking until approved system security adapters pass independent tests. Do not silently add system libraries. Never weaken security to satisfy dependency minimization. Retain existing GTK Rust demo as excluded reference; do not re-enable its external crate.

## Engineering

Inspect HEAD and current working tree; select first ready pass. Keep Rust readable with typed errors, checked arithmetic, bounded allocations, explicit resource lifetimes and domain comments. Separate app core from small reviewed native ABI shims. No unnecessary unsafe; isolate unavoidable FFI in reviewed modules. Do not execute imported code. Build/test with a preinstalled stable Rust toolchain, lockfile and scripts/check-offline.sh. Verify Cargo metadata includes repository-only packages and a clean empty cache succeeds. Run in network-isolated runner as a separate gate; no external CI actions or automatic package/image downloads. Record exact compiler/linker/runtime versions. Preserve license and accepted work. No force-push or destructive changes.

## Security

Use synthetic messages and local servers. No real mail, secrets, keys or account identifiers in Git/CI/logs. Use system-browser OAuth PKCE, consent, scoped accounts and secure OS keyring; fail closed, no plaintext fallback. Enforce verified TLS with no downgrade. Plain text or sanitized inert HTML, block remote resources by default, explicit attachment save, safe paths and no execution. Explicit send authorization; no blind retry after ambiguous delivery. Preserve BCC privacy, account isolation, durable outbox, non-destructive sync and backup/restore. Rules cannot execute programs or auto-send; archive preview and restoration required. No compliance, E2EE or provider support claims without evidence.

## UI

Keep compact menu/toolbar, independently toggleable shortcut bar and folder tree, bottom preview default, optional right/hidden layout, native reader/compose, dense sortable columns and keyboard focus. Use original branding and accessible native controls. Do not claim a running desktop until Linux interaction and accessibility testing passes. Unsupported features disabled/omitted. No ribbon or compulsory web UI.

## Evidence and ownership

Platform owns offline graph and local build; parser owns formats; storage owns persistence; UI owns native platform adapter; security owns approved crypto/credential boundary; protocol owns state machines; QA independently tests. These are responsibilities, not launched agents. Record per-pass exact commit, commands, toolchain/OS, fixture hashes, dependency inventory, exit results, runtime screenshots where appropriate, failed gates and next action in evidence/Pxx.md and docs/STATUS.md. Unrun checks PENDING. Maintainer approves scope and release.

## Phased implementation and maintainability gates

Read docs/PHASE_GATES.md, docs/GATE_REGISTER.tsv, docs/QA.md, docs/CODE_REVIEW.md, docs/MAINTAINER.md and docs/AGENT_WORKFORCE.md. Follow each pass entry/exit gate and use evidence/templates/PASS.md and REVIEW.md. Update STATUS and gate register with actual evidence in each implementation commit. Keep human-readable module notes and domain comments; reviewers must independently inspect changes and run available tests. No self-certified acceptance, no promotion of unrun tests, no unapproved dependency or external repository access. P01 is accepted. P02 (approved GTK4 C ABI only) and P03 are independent ready implementation workstreams; use current STATUS and gate register to select the next unaccepted subpass. P06 security exceptions remain unapproved.
