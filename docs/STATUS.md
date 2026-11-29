# Status

## Current checkout and build-guide update (2026-11-29)

Upstream `main` source commit inspected: `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`, with root tree `5635fdbc71b262801f10cd418feb7ab25807c009`. The local tracked source tree matched that upstream tree exactly. The shell could not resolve `github.com`, so the upstream Git history could not be cloned; the local branch `codex/build-instructions` starts from a clearly labeled snapshot commit `afc0592a2427506ddbeba68fbc7bd815f6fcae9d`, not the upstream commit.

Added `docs/BUILDING.md` and linked it from the README. The guide distinguishes the current P01 inventory CLI from the planned Outlook 2000-inspired desktop application and documents the offline build, CLI usage, P01 quality helper, and network-isolation requirement.

Observed host: Linux x86_64; `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, stable toolchain `stable-x86_64-unknown-linux-gnu`, `rustfmt 1.11.0-stable`, Clippy `0.1.100`, Python `3.14.10`.

P01 execution: `sh scripts/check-offline.sh` exited 0 twice, including under this command runner's restricted-network sandbox. Formatting, Clippy, locked all-target build, both inventory tests, repository-only Cargo graph and the synthetic fixture inventory passed. Socket probes for IPv4, IPv6 and packet sockets were denied by the runner with `EPERM`. The debug and release CLI builds succeeded. Release baseline: 479,952 bytes; linked to `libgcc_s`, `libc` and the ELF loader; one 297-byte fixture inventory measured 0.004241 seconds and 16,856 KiB child peak RSS on this host. Fixture SHA-256: `94383bc5d42ae55e4e326379694fd6633d332eccf70da6c1b4bed3e4750820b9`.

P01 is **ACCEPTED**: implementation-side execution, independent QA and code review passed, and the maintainer accepted the gate on 2026-11-29. P02 also has an explicit maintainer approval to evaluate and implement GTK4's system C ABI through a narrow repository-owned shim; the detailed ABI boundary is recorded in `docs/adr/0001-native-ui-gtk4-c-abi.md`. At the P01 acceptance checkpoint, the binary was only the read-only inventory CLI; no desktop or release acceptance is implied. Details: `evidence/P01-run.md`, `evidence/P01-qa-review.md`, and `evidence/P01-maintainer-acceptance.md`.

P02 is **REVIEW** at merged `main` commit `2f18771`: the GTK4 shell routes synthetic preview and reader content through the bounded inert MIME decoder. The full offline helper, desktop model tests, and feature-gated desktop build pass; independent code and security review of the integration passes. A fresh display launch still fails with `Gtk-WARNING: Failed to open display`, so actual Linux interaction, screenshot, keyboard/layout, and accessibility evidence remain PENDING. Qualification remains tracked in [#6](https://github.com/pskeffington/open_mail/issues/6). No live mail or transport is implemented.

The P02 reader-navigation update adds previous/next controls to the synthetic reader, scoped to the current folder with no wraparound. Three UI-model tests, desktop-target Clippy/build, and independent code/security reviews pass. A fresh desktop launch still fails because this execution environment cannot open its display; GUI keyboard, focus, accessible-name and screen-reader behavior remain PENDING. P02 stays in REVIEW until display-enabled interaction and accessibility checks pass. See `evidence/P02.md`.

P03a source was integrated by PR #3 at `726ba5c23dfdaa90e01acfa5e30635a26096390b`; later merged work adds transfer decoding, multipart structure, disposition metadata, charset decoding, inert preview, RFC 2231 display values, and related-root selection. P03f merged in PR #16 at `2f18771`; the exact merged tree passes the full offline helper and independent code, security, and QA reviews. P03 remains **IN PROGRESS** until the maintainer records explicit acceptance. P04 storage implementation remains gated on that acceptance.

P04 architecture is recorded as a proposal in [ADR 0004](adr/0004-local-mailbox-store.md), merged by PR #15. No storage implementation or data format is approved. P04 remains blocked on P03 acceptance, secure ID generation, filesystem safety, metadata/recovery, and durability decisions.

P06 remains **REVIEW**, with no TLS, CA-store, CSPRNG, Secret Service, or OAuth transport facility approved. A read-only host inventory and security-decision checklist are recorded in `evidence/P06-readiness.md`. The installed OpenSSL package is 4.1.0-1 and has not been qualified against current upstream advisories; library and CA-bundle availability is not a security approval.

## Initial scaffold status (baseline 5561a006ae3370505f5905c34b327dcfd3ab727e)

Read-only inventory CLI, tests and optional GTK4 Rust demo. Cargo manifest declared an external gtk4 crate; lockfile absent. User requested in-house lightweight dependencies and cryptographic exception review.

At that historical checkpoint, the external Cargo dependency had been removed; active CLI only; former GUI source preserved and excluded via autobins=false. Added offline configuration, minimal lockfile and clean-cache build/graph-check script. Security and platform exception register, roadmap and instructions updated. No external libraries added. No code executed against live accounts.

At that checkpoint P01 was READY / execution pending. P02 NOT STARTED under new platform policy; prior UI prototype remains unverified. P06 security dependency review documented, integration pending explicit decision and independent tests. P03–P05 and P07–P12 NOT STARTED.

Initial environment inspection at that scaffold baseline found cargo and rustc unavailable; cc and pkg-config were present. No Rust compilation, Clippy, lockfile generation, desktop runtime, crypto, network, CI or regression tests had been observed at that time. Do not treat authored lockfile or script as passing execution. No agents independently launched.

Next at that checkpoint: run P01 on a pre-provisioned Linux toolchain in isolated network; verify the committed lockfile. Review system OpenSSL/CA/keyring and native GUI adapter policy. Blocked security/GUI integrations do not block offline parser and data design after P01.

## Engineering governance update

At that governance update, baseline 4569dbaa6d08aed70d6dd33406a0876751717365 was inspected and detailed P01–P12 pass gates, 28 planned QA checks, review/maintainer standards, role assignments and evidence templates were added. No application code, dependency graph or license changes were made in that documentation pass. P01 was READY / execution pending; P06 was REVIEW only and system exceptions were not approved. P02 requires platform ABI approval. The current P01 execution evidence and reviewer state are recorded above.

## P03b transfer decoder candidate (2026-11-29)

The P03b transfer decoders and unstructured encoded-word decoder are merged and covered by the cumulative offline suite. Their scope and limits remain documented in `evidence/P03b.md` and `evidence/P03b-encoded-words.md`; structured address decoding is not included.

P03b encoded-word continuation is on `codex/p03b-encoded-words`, stacked on transfer-decoder PR #7. It adds a bounded unstructured-header RFC 2047 API for B/Q encodings and UTF-8, US-ASCII, and ISO-8859-1 only. It does not decode structured address fields or body charsets. Malformed syntax remains literal, while unsupported charsets and invalid decoded bytes are errors; callers must fall back to original raw field bytes on error. C0/C1 and bidi formatting controls are rejected. Independent re-review is pending; see the branch evidence and tests.

## P03c multipart parser candidate (2026-11-29)

The bounded `parse_mime()` parser and typed disposition follow-ons are merged (PRs #10 and #12). They preserve borrowed leaf bytes and raw disposition parameters, including uninterpreted `filename*` bytes. The legacy `parse()` remains text/plain-only. See `evidence/P03c.md` and `evidence/P03d.md`.

## P03d Content-Disposition metadata candidate (2026-11-29)

PR #13 merged strict charset conversion and inert plain-text preview. PR #14 integrated that API into the synthetic GTK preview and reader. P02 remains **REVIEW** because this runner cannot connect the GTK process to the host display; see `evidence/P02.md`.

## P03f RFC 2231 display values and related roots (2026-11-29)

P03f merged in PR #16 at `2f18771`. It adds bounded `MimeDisposition::decoded_filename()` for a strict RFC 2231 subset while preserving raw parameters, and resolves `multipart/related` root selection using `start` or first-child default plus the required matching `type`. Missing, ambiguous, malformed, or mismatched roots fail closed; only the selected root goes through inert text preview. The exact merged tree passes the full offline helper, desktop model tests/build, and independent code, security, and QA reviews. See `evidence/P03f.md`. P03 remains **IN PROGRESS** pending explicit maintainer acceptance; P04 implementation stays gated.
