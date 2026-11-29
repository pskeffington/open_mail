# P03b — bounded RFC 2047 unstructured header decoding

State: **REVIEW**. This candidate adds a standalone API to decode encoded-words in unstructured header field values. It is stacked on transfer-decoder PR #7 and does not alter P03a parsing.

## Provenance and scope

- Baseline: `29c6f4b97831a4268f5ac78ca481fb25d0b0cd37` (P03b transfer decoder candidate).
- Branch: `codex/p03b-encoded-words`.
- Specification: [RFC 2047](https://www.rfc-editor.org/rfc/rfc2047.html), sections 2–6 (accessed 2026-11-29).
- Supports B/Q encodings and UTF-8, US-ASCII, ISO-8859-1/LATIN1.
- Encoded words are recognized only at the value start or after SP/HT. Adjacent encoded words suppress the separating linear whitespace. Word length is capped at 75 characters.
- Structured address fields and MIME parameters must be parsed before any encoded-word display decoding. The API is named for unstructured field values and is not wired into UI rendering.
- Raw unencoded text must be ASCII. Malformed encoded-word syntax is preserved as literal ASCII; syntactically valid words with unsupported charsets/encodings or invalid decoded bytes return typed errors. Decoded C0/C1 and bidi formatting controls are rejected. Callers must fall back to original raw field bytes on errors; this is not a complete UI sanitization layer.
- No dependencies, file/network access, unsafe code, HTML rendering, or body charset support.

## Changed paths

- `src/message_format/mod.rs`
- `tests/message_format.rs`
- `docs/MIME_SUPPORT.md`
- `docs/STATUS.md`
- `ROADMAP.md`

## Checks

- `cargo fmt --all` — PASS, exit 0.
- `CARGO_TARGET_DIR=/home/sysadmin/open_mail-p03b-target cargo test --offline --locked --test message_format` — PASS, 15 tests.
- `CARGO_TARGET_DIR=/home/sysadmin/open_mail-p03b-target cargo clippy --offline --locked --all-targets -- -D warnings` — PASS, exit 0.
- `git diff --check` — PASS, exit 0.
- `TMPDIR=/home/sysadmin/open_mail-p03b-text-tmp CARGO_TARGET_DIR=/home/sysadmin/open_mail-p03b-text-helper-target sh scripts/check-offline.sh` — PASS; repository-local Cargo graph, format, Clippy, build, 13 unit + 2 inventory + 15 message-format tests, and 297-byte inventory.
- Independent verification/code review recheck — PENDING for this continuation.

P03 remains IN PROGRESS. Multipart parsing and body charset decoding remain next; P04 storage stays gated on accepted P03.
