# P03a independent QA review

Date: 2026-11-29.

Reviewer: independent QA/verifier subagent (`/root/p03a_verifier`), separate from the parser implementation session.

Decision: **PASS for P03a implementation checks; no gate acceptance implied.** Maintainer acceptance remains pending.

## Baseline and scope

- Branch: `codex/p03a-parser`.
- Source baseline: `6758cfd522f2bdf4d9ec2ff9298b5e4f317d4871`.
- Reviewed the staged parser module, public API, integration/unit tests, hand-authored fixtures, support documentation and implementation evidence.
- Scope is P03a byte-preserving message framing, ordered headers and the documented `text/plain` identity-transfer subset. No full MIME, storage, desktop or transport acceptance is claimed.

## Independent commands and results

- `cargo test --offline --locked --test message_format` — exit 0; 5 passed, 0 failed.
- `cargo test --offline --locked --all-targets` — exit 0; 13 library unit tests, 2 inventory integration tests and 5 parser integration tests passed (20 passed, 0 failed).
- `sh scripts/check-offline.sh` — exit 0. The helper reported a repository-local Cargo graph; formatting, Clippy with warnings denied, locked all-target build/tests and the fixture inventory smoke check passed. Inventory output: `297 bytes\t"fixtures/demo.eml"`.
- `git diff --cached --check` — exit 0; no whitespace errors reported.
- `sha256sum fixtures/messages/p03a_basic.eml fixtures/messages/p03a_folded.eml fixtures/messages/p03a_lf_only.eml` — hashes matched the evidence record:
  - `p03a_basic.eml`: `3256ada9e21919d1740e981731797c34066f167e8a5b7e621bf3675b9db9345e`
  - `p03a_folded.eml`: `e38e08775454aeee651e02e9b3f43d7d57ffc0d6b94a6d6297205f94ed58850b`
  - `p03a_lf_only.eml`: `1462307f7b2c7001dcf98c4b8f6c094f3050d8313ccff89564ca5596713e79c5`

## Findings

No blocking parser findings. The implementation enforces the documented message, header-block, physical-line and field-count limits; rejects malformed/mixed header framing, orphan folds, duplicate singleton content declarations and unsupported media/transfer encodings; preserves raw body/header bytes; and does not perform lossy decoding or network access.

Minor documentation clarification recommended: `docs/MIME_SUPPORT.md` says ordered duplicate fields are preserved without noting the exception that duplicate `Content-Type` and `Content-Transfer-Encoding` fields are rejected. The implementation and `evidence/P03a.md` document the exception; qualify the support-table wording for consistency.

## Limits and gate state

P03a does not decode encoded words, charsets, base64 or quoted-printable; does not parse multipart or sanitize/render HTML; and does not provide persistence, transport or a desktop workflow. The parser returns bytes, not display-ready text. This QA review does not accept P03a or P03 overall. Code review and maintainer acceptance remain pending; P04 stays gated on accepted P03.
