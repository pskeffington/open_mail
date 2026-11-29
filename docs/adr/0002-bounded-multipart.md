# ADR 0002: bounded byte-preserving multipart parsing

Status: Accepted for implementation design; parser support remains pending.
Date: 2026-11-29
Source baseline: P03b encoded-word branch `a551519e4345079d98a922bfd35991803e9fc5e4`.

## Context

P03a preserves message and body bytes but rejects multipart content. Production
mail parsing needs a predictable, inert representation for nested parts before
local storage or display can consume MIME structure. RFC 2046 defines boundary
delimiters and multipart body structure. The implementation must keep that
structure separate from rendering or attachment execution.

## Decision

- Represent each part as parsed bounded headers plus a borrowed raw body slice;
  preserve the original whole message bytes and do not copy part bodies.
- Parse `multipart/*` only after strict Content-Type parameter and boundary
  parsing. Boundary values must satisfy RFC 2046 syntax and the 1–70 octet
  bound. Delimiter matching is exact at line starts and permits only the RFC
  delimiter suffix and transport padding; prefix lookalikes are body bytes.
- Require a closing delimiter. Treat preamble and epilogue as opaque ignored
  bytes. Recognize nested multipart recursively with outer-boundary termination
  handled at the right nesting level.
- Set explicit caps: nesting depth 8, total parts 64, aggregate part header
  bytes 64 KiB, and aggregate part body bytes 8 MiB. Check counters before
  allocation or descent and return typed errors on limit or malformed input.
- Keep transfer decoding, body charset decoding, HTML, attachment saving, and
  UI rendering out of this parser change. A part's unsupported transfer or
  media type must remain explicit and inert.

## Validation contract

Use hand-authored fixtures for ordinary multipart, nested multipart, preamble
and epilogue, empty parts, delimiter-prefix near misses, transport padding,
truncated close markers, malformed parameters, excessive depth, excessive part
count, and aggregate byte limits. Assert exact borrowed part bytes, headers,
ordering, and delimiter semantics. No lossy string conversion or network I/O.

## Consequences

This gives storage a bounded structural input while leaving full MIME
conformance and display behavior out of scope. Boundary recognition must be
tested across CRLF and the repository's documented LF-only input policy.

## Primary specification

[RFC 2046, section 5.1](https://www.rfc-editor.org/rfc/rfc2046.html#section-5.1).
