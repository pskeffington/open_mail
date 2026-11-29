# OPEN Mail — engineering roadmap

Goal: independently deployable Linux native mail client, classic Outlook 2000 workflow, modern secure transport and local data ownership. Thunderbird is the free comparison baseline. No mail hosting, bulk outreach, Office editing, independent document signing engine or other OPENsource applications. Optional future signing handoff only. No feature parity claim.

| Pass | Prerequisites | Deliverable / acceptance | Status |
|---|---|---|---|
| P01 | Source baseline | Pin stable Rust, generate lockfile, fmt/Clippy/build/test CLI and desktop; synthetic inventory result and Linux CI | READY / build pending |
| P02 | P01 | Native desktop layout; menus, shortcut/folder toggles, bottom/right/hidden preview, message selection and separate reader; actual Linux screenshots and keyboard exercise | Prototype authored, unverified |
| P03 | P01 | Reviewed MIME/protocol library ADR; synthetic multipart, Unicode, encoded headers, malformed input with bounded parsing | NOT STARTED |
| P04 | P03 | Local SQLite/project store, import/export EML, folder hierarchy, archive, flags, FTS; exact round trip and restore | NOT STARTED |
| P05 | P02,P04 | Real local inbox and compose/drafts, sortable columns, inline AutoPreview, safe attachment save and keyboard navigation; offline end-to-end | NOT STARTED |
| P06 | P04 | Keyring, browser OAuth PKCE, TLS policy and fake-server tests for auth failure/revocation | NOT STARTED |
| P07 | P05,P06 | Local IMAP sync, UIDVALIDITY, reconnect, conflict-safe flags/folder changes; no silent data loss | NOT STARTED |
| P08 | P07 | SMTP explicit send, durable outbox, uncertainty handling, reply/reply-all/forward, BCC and draft persistence tested on local server | NOT STARTED |
| P09 | P08 | Authorized generic IMAP/SMTP then Gmail/Exchange adapters, separate provider tests and tenant consent; no bypass | NOT STARTED |
| P10 | P05,P07 | Rules wizard, manual archive and opt-in retention, preview and restore, no permanent delete by default | NOT STARTED |
| P11 | P09 | Contacts, distribution lists, calendar, tasks, ICS/vCard and optional CalDAV/CardDAV/Graph; sync conflict/timezone tests | NOT STARTED |
| P12 | P09,P10 | Linux package, migration/backup, accessibility/security/SBOM, measured comparison with Thunderbird, actual runtime review | NOT STARTED |

P01 command sequence: inspect files and toolchain; install required Linux GTK development package; cargo generate-lockfile; cargo fmt --all; cargo fmt --all -- --check; cargo clippy --all-targets --locked -- -D warnings; cargo clippy --all-targets --features desktop --locked -- -D warnings; cargo build --locked; cargo test --locked; cargo build --locked --features desktop --bin open-mail-desktop; cargo test --locked --features desktop; cargo run --locked --bin open_mail -- inventory fixtures. Add CI only after verifying dependency/toolchain pins. Preserve the synthetic source fixture hash. No live mail.

Release R0: synthetic prototype. R1: secure authorized generic IMAP/SMTP, offline mail and native UI. R2: qualified provider adapters, rules/archive, groupware. P11 may be deferred from R1. Each accepted method and provider is independently qualified. If blocked, preserve previous state, record defect and remediate. Roles: platform, UX, protocol, security, storage, groupware and independent QA; maintainer is release authority. No staff assignment implied.
