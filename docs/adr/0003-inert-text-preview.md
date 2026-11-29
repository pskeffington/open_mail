# ADR 0003: bounded inert text preview

Status: Accepted for implementation design; preview support remains a candidate.
Date: 2026-11-29
Source: merged P03c MIME parser plus P03d disposition candidate.

## Context

MIME transfer encodings and charsets must be decoded in a defined order without
turning arbitrary message content into active HTML or trusting attachment names.
The UI needs a deterministic plain-text preview while preserving raw message
bytes and reporting malformed input explicitly.

## Decision

- Decode Content-Transfer-Encoding before charset conversion.
- Initial charset subset is strict UTF-8, US-ASCII, and ISO-8859-1; missing
  charset uses the MIME text default US-ASCII. Unknown/invalid charsets fail
  explicitly; raw source bytes remain available through the MIME tree.
- Return bounded text only. Reject prohibited controls and bidi formatting
  controls, mixed/bare line endings, unknown CTE, and decoded output over the
  configured bound. Do not use lossy conversion.
- Never render HTML, execute attachments, fetch remote or `cid:` resources, or
  treat disposition parameters as safe display strings or paths.
- For multipart/alternative try supported `text/plain` candidates from last to
  first, falling back when a preferred candidate has unsupported encoding or
  charset. For multipart/mixed choose the first eligible inline plain-text leaf.
  Do not descend into other multipart subtypes, including digest, related,
  signed, report, and unknown extensions; do not select attachments or
  `message/rfc822`.

## Consequences

This is a safe text subset, not complete MIME display behavior. RFC 2231
filename decoding, `multipart/related` root binding, HTML sanitization/rendering,
attachment saving, and actual UI preview integration remain separate gates.

## Primary specifications

- [RFC 2045](https://www.rfc-editor.org/rfc/rfc2045.html)
- [RFC 2046, sections 4.1 and 5.1.4](https://www.rfc-editor.org/rfc/rfc2046.html)
