# OPEN Mail — in-house engineering roadmap

Goal: independently deployable Linux native mail client, classic Outlook 2000 workflow, modern secure transport, minimal runtime and local data ownership. Thunderbird is the free comparison baseline. No mail hosting, bulk outreach or other OPENsource applications.

Application code uses Rust std and repository-local modules only. All proposed native security and platform exceptions are listed in docs/DEPENDENCIES.md. No custom crypto; no remote source access during build. Preserve original desktop reference and accepted local behavior.

| Pass | Prerequisites | Deliverable / acceptance | Status |
|---|---|---|---|
| P01 | Source baseline | Offline locked CLI/core build with empty Cargo cache, graph check, fmt/Clippy/tests and actual inventory run | ACCEPTED; execution and independent QA/code review passed; maintainer accepted |
| P02 | P01, platform decision | In-house native system-ABI adapter and original desktop layout; menus, shortcuts/folders, bottom/right/hidden preview, reader; actual Linux keyboard/runtime evidence | REVIEW; synthetic GTK4 shell source reviewed; qualification #6 pending |
| P03 | P01 | In-house bounded RFC message/MIME parser; plain text, encoded headers, multipart, Unicode and malformed inputs; no code execution | IN PROGRESS; P03a–P03e and GTK preview wiring are merged; P03f adds bounded RFC 2231 display values and `multipart/related` root selection; cumulative maintainer acceptance pending |
| P04 | P03 | Local file-backed message store, immutable EML, metadata, folders/flags/search, atomic updates and restore | NOT STARTED; storage architecture proposal in ADR 0004; implementation gated on P03 and security-boundary decisions |
| P05 | P02,P04 | Local inbox, drafts, compose, safe attachment save, sortable columns and AutoPreview; offline end-to-end | NOT STARTED |
| P06 | P01, SEC review | Approved local system TLS/crypto/keyring adapters; known-answer tests, certificate failure fixtures, OAuth fake-server and no plaintext fallback | REVIEW; integrations not authorized or implemented; no authenticated networking until explicit security approval and qualification |
| P07 | P05,P06 | In-house IMAP state machine, UIDVALIDITY, bounded responses, reconnect and non-destructive conflict tests | NOT STARTED |
| P08 | P07 | In-house SMTP state machine, explicit send, durable outbox, ambiguous-delivery handling, BCC and local-server tests | NOT STARTED |
| P09 | P08, OAuth transport review | Authorized generic IMAP/SMTP, then separate provider adapters; verify tenant consent and exact capability scope | NOT STARTED |
| P10 | P05,P07 | Local rules wizard, archive/retention, dry-run and restore; no permanent deletion by default | NOT STARTED |
| P11 | P09 | Contacts, groups, calendar/tasks, in-house ICS/vCard parsing and optional approved service transport; timezone/conflict tests | NOT STARTED |
| P12 | P09,P10 | Linux package, dependency/SBOM/security/accessibility review, recovery and measured resource/use-case comparisons | NOT STARTED |

P01 was executed with a preinstalled toolchain, repeated under the command runner's restricted-network sandbox, independently reviewed and accepted; see `evidence/P01-run.md`, `evidence/P01-qa-review.md` and `evidence/P01-maintainer-acceptance.md`. No external actions or downloads were used. P02's GTK4 C ABI approval is recorded in `docs/adr/0001-native-ui-gtk4-c-abi.md`; UI source implementation is reviewed; fresh build, runtime and accessibility acceptance remain pending. P06 security review may proceed in parallel where interfaces do not overlap. If a future platform/security exception is not approved, stop that integration; do not replace cryptography or remove certificate verification. P06 must pass before authenticated networking.

Release R0: verified offline core and desktop. R1: qualified secure generic mail and local store. R2: provider adapters, rules/archive and groupware. Track resource measurements (release binary size, linked libs, peak/idle RSS, startup, representative mailbox indexing/search), baseline before setting thresholds. Separate compiled, executed, inspected and accepted states. Maintainer approves release.

## Detailed execution and review contracts

- [Phased entry/exit gates](docs/PHASE_GATES.md)
- [Gate register](docs/GATE_REGISTER.tsv)
- [QA and regression matrix](docs/QA.md)
- [Code review](docs/CODE_REVIEW.md)
- [Maintainer handbook](docs/MAINTAINER.md)
- [Agent roles and task dispatch](docs/AGENT_WORKFORCE.md)
- [Pass evidence template](evidence/templates/PASS.md) and [review template](evidence/templates/REVIEW.md)

These contracts refine, not replace, the P01–P12 sequence. P01 is accepted. P02's ABI decision is accepted but runtime qualification remains; P06 retains its security-facility approval and independent-test gates. Keep gate register and STATUS synchronized with observed evidence. No schedule or staffing assignment has been invented.
