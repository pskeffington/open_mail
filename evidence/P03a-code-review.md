# P03a independent code review

Date: 2026-11-29.

Reviewer: independent code-review subagent (`/root/p03a_code_review`), separate from the implementation and QA verifier.

## Refs and scope

- Base commit: `6758cfd522f2bdf4d9ec2ff9298b5e4f317d4871` (`codex/decision-approvals`), which records P01 acceptance and the GTK4 ABI decision.
- Candidate branch: `codex/p03a-parser`; source changes were staged, with a one-line documentation clarification applied afterward. No candidate commit existed at review time.
- Reviewed: `src/lib.rs`, `src/message_format/mod.rs`, `tests/message_format.rs`, the three synthetic P03a fixtures, `docs/MIME_SUPPORT.md`, and `evidence/P03a.md`.

## Findings and disposition

The first version of the MIME support table said duplicate headers were preserved without noting that duplicate `Content-Type` and `Content-Transfer-Encoding` are rejected as ambiguous. This wording was corrected to distinguish preserved non-singleton duplicates from rejected singleton duplicates.

No blocking parser correctness, input-boundary, byte-preservation, allocation, error-model, dependency, or scope findings remain in the reviewed candidate. The implementation enforces the documented limits and rejects unsupported media and transfer encodings. It does not decode or display message bytes.

## Checks and limits

- `git diff --cached --check` — exit 0.
- `git diff --check` — exit 0.
- No tests or builds were run by this reviewer; independent QA execution is recorded in `evidence/P03a-qa-review.md`.

P03a remains **REVIEW**, pending maintainer acceptance. This review does not accept P03 overall, full MIME support, persistence, or a working mail client. Encoded words, charset and transfer decoding, multipart parsing, attachment handling, HTML sanitization/rendering, storage, and UI integration remain outside this subpass.
