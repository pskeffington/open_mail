# Status

## Current checkout and build-guide update (2026-11-29)

Upstream `main` source commit inspected: `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`, with root tree `5635fdbc71b262801f10cd418feb7ab25807c009`. The local tracked source tree matched that upstream tree exactly. The shell could not resolve `github.com`, so the upstream Git history could not be cloned; the local branch `codex/build-instructions` starts from a clearly labeled snapshot commit `afc0592a2427506ddbeba68fbc7bd815f6fcae9d`, not the upstream commit.

Added `docs/BUILDING.md` and linked it from the README. The guide distinguishes the current P01 inventory CLI from the planned Outlook 2000-inspired desktop application and documents the offline build, CLI usage, P01 quality helper, and network-isolation requirement.

Observed host: Linux x86_64; `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, stable toolchain `stable-x86_64-unknown-linux-gnu`, `rustfmt 1.11.0-stable`, Clippy `0.1.100`, Python `3.14.10`.

P01 execution: `sh scripts/check-offline.sh` exited 0 twice, including under this command runner's restricted-network sandbox. Formatting, Clippy, locked all-target build, both inventory tests, repository-only Cargo graph and the synthetic fixture inventory passed. Socket probes for IPv4, IPv6 and packet sockets were denied by the runner with `EPERM`. The debug and release CLI builds succeeded. Release baseline: 479,952 bytes; linked to `libgcc_s`, `libc` and the ELF loader; one 297-byte fixture inventory measured 0.004241 seconds and 16,856 KiB child peak RSS on this host. Fixture SHA-256: `94383bc5d42ae55e4e326379694fd6633d332eccf70da6c1b4bed3e4750820b9`.

P01 is **ACCEPTED**: implementation-side execution, independent QA and code review passed, and the maintainer accepted the gate on 2026-11-29. P02 also has an explicit maintainer approval to evaluate and implement GTK4's system C ABI through a narrow repository-owned shim; the detailed ABI boundary is recorded in `docs/adr/0001-native-ui-gtk4-c-abi.md`. At the P01 acceptance checkpoint, the binary was only the read-only inventory CLI; no desktop or release acceptance is implied. Details: `evidence/P01-run.md`, `evidence/P01-qa-review.md`, and `evidence/P01-maintainer-acceptance.md`.

P02 is **REVIEW**: optional feature-gated `open_mail_desktop` synthetic GTK4 shell added. Source code/security reviews reported no findings at `0ac8681a604e9372e8074b27a71b465f6c796560`; qualification remains tracked in [#6](https://github.com/pskeffington/open_mail/issues/6). Original candidate builds and CLI link checks are recorded in `evidence/P02.md`; window lifetime and row-activation corrections await fresh checks. Display launch was blocked on the original runner, so real Linux interaction, keyboard/layout, and accessibility evidence remain PENDING. No live mail or transport is implemented.

P03a bounded byte-preserving parser source was integrated by PR #3 at `726ba5c23dfdaa90e01acfa5e30635a26096390b` following clean code/security review at `8fb42e29c3e89305739f96b9165d05f1701162f8`. Fresh offline regression/independent execution evidence remains pending in [#5](https://github.com/pskeffington/open_mail/issues/5). P03a remains **REVIEW**, P03 remains **IN PROGRESS**. Full MIME, storage, transport and release are not accepted.

## Initial scaffold status (baseline 5561a006ae3370505f5905c34b327dcfd3ab727e)

Read-only inventory CLI, tests and optional GTK4 Rust demo. Cargo manifest declared an external gtk4 crate; lockfile absent. User requested in-house lightweight dependencies and cryptographic exception review.

At that historical checkpoint, the external Cargo dependency had been removed; active CLI only; former GUI source preserved and excluded via autobins=false. Added offline configuration, minimal lockfile and clean-cache build/graph-check script. Security and platform exception register, roadmap and instructions updated. No external libraries added. No code executed against live accounts.

At that checkpoint P01 was READY / execution pending. P02 NOT STARTED under new platform policy; prior UI prototype remains unverified. P06 security dependency review documented, integration pending explicit decision and independent tests. P03–P05 and P07–P12 NOT STARTED.

Initial environment inspection at that scaffold baseline found cargo and rustc unavailable; cc and pkg-config were present. No Rust compilation, Clippy, lockfile generation, desktop runtime, crypto, network, CI or regression tests had been observed at that time. Do not treat authored lockfile or script as passing execution. No agents independently launched.

Next at that checkpoint: run P01 on a pre-provisioned Linux toolchain in isolated network; verify the committed lockfile. Review system OpenSSL/CA/keyring and native GUI adapter policy. Blocked security/GUI integrations do not block offline parser and data design after P01.

## Engineering governance update

At that governance update, baseline 4569dbaa6d08aed70d6dd33406a0876751717365 was inspected and detailed P01–P12 pass gates, 28 planned QA checks, review/maintainer standards, role assignments and evidence templates were added. No application code, dependency graph or license changes were made in that documentation pass. P01 was READY / execution pending; P06 was REVIEW only and system exceptions were not approved. P02 requires platform ABI approval. The current P01 execution evidence and reviewer state are recorded above.

## P03b transfer decoder candidate (2026-11-29)

Current candidate baseline is `aa04abf0a2a64a8be660a7b8f67466643df24dc2`. Standalone bounded base64 and quoted-printable byte decoders were added without changing P03a parsing. Implementation checks passed; independent verification and review are PENDING. See `evidence/P03b.md`. P03 remains IN PROGRESS; multipart, encoded words, charset decoding and P04 storage are not accepted.

P03b encoded-word continuation is on `codex/p03b-encoded-words`, stacked on transfer-decoder PR #7. It adds a bounded unstructured-header RFC 2047 API for B/Q encodings and UTF-8, US-ASCII, and ISO-8859-1 only. It does not decode structured address fields or body charsets. Malformed syntax remains literal, while unsupported charsets and invalid decoded bytes are errors; callers must fall back to original raw field bytes on error. C0/C1 and bidi formatting controls are rejected. Independent re-review is pending; see the branch evidence and tests.

## P03c multipart parser candidate (2026-11-29)

A bounded `parse_mime()` candidate is recorded in `evidence/P03c.md`. It parses nested multipart structure and preserves borrowed leaf bytes, with explicit limits and malformed delimiter handling. Focused and full offline checks pass, and independent code review passes after a zero-part multipart regression fix. The legacy `parse()` remains text/plain-only. Content-Disposition validation is present, but typed disposition/attachment metadata, charset conversion, inert preview integration and overall P03 acceptance remain pending. P03 stays **IN PROGRESS**; P04 remains gated on P03 acceptance. P02 runtime/accessibility qualification is also still pending.

## P03d Content-Disposition metadata candidate (2026-11-29)

A typed disposition metadata follow-on is in progress on `codex/p03d-disposition`; see `evidence/P03d.md`. The API classifies attachment/inline/unknown tokens and preserves bounded raw parameter values, including uninterpreted `filename*`. Filename decoding/safe save, charset conversion, inert preview, independent review and full P03 acceptance remain pending. P04 is still gated on accepted P03.


## P03e charset decoding and inert text preview candidate (2026-11-29)

On `codex/p03e-text-preview`, `build_text_preview()` transfer-decodes then strictly converts UTF-8, US-ASCII, or ISO-8859-1 into inert text; it rejects unsupported/ambiguous charsets, malformed line endings, controls, bidi formatting controls, and unknown transfer encodings. It selects only eligible `text/plain`, uses the last supported alternative in `multipart/alternative`, skips attachments/digest/related/HTML, and does not integrate with the desktop UI. Evidence and tests are being prepared; independent review and overall P03 acceptance remain pending. P04 remains gated on accepted P03.
