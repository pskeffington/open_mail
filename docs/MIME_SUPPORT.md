# Message format support

The current P03a parser validates a small header/plain-body subset. Standalone
P03b transfer decoders are under review; they are not yet wired into `parse()`
or the desktop. This remains a limited subset, not complete MIME/RFC 5322
support. See `src/message_format/`, `evidence/P03a.md`, and `evidence/P03b.md`.

| Input | P03a behavior |
|---|---|
| Header line endings | Consistent CRLF or LF-only within the header block; mixed endings and bare carriage returns are rejected |
| Header fields | Order and duplicate non-singleton fields are preserved; duplicate `Content-Type` and `Content-Transfer-Encoding` fields are rejected as ambiguous; field names are validated; folded lines are unfolded by removing the line break and keeping continuation whitespace |
| Header values and body | Exposed as bytes; no lossy conversion, charset conversion, or display-safety guarantee |
| Content-Type | Missing or `text/plain` (case-insensitive; parameters retained but not interpreted; bounded comments and CFWS supported around media-type tokens) |
| Content-Transfer-Encoding | Missing, `7bit`, `8bit`, or `binary`; bounded comments and CFWS around the token; bytes are not transformed |
| `7bit` body | Bytes above `0x7f` are rejected |
| Encoded words | Standalone unstructured-header decoder under review: B/Q with UTF-8, US-ASCII, ISO-8859-1; structured fields must be parsed before display decoding |
| Body charsets, multipart, HTML | Unsupported by the top-level parser; non-plain media returns an explicit error |
| Base64 and quoted-printable | Standalone bounded P03b byte decoders under review; MIME base64 ignores non-alphabet bytes; quoted-printable validates line breaks/escapes and removes literal transport padding; top-level parser still rejects these transfer declarations; see `evidence/P03b.md` |

Limits: 8 MiB total input, 64 KiB header block including the separator, 998
bytes per physical header line excluding its line ending, and 256 fields. These
are defensive parser limits, not performance targets. Header values allow
horizontal tab and high bytes but reject other ASCII controls and DEL. The
parser preserves the original input slice so callers can retain exact raw
message bytes.

Do not render `Header::value()` or `ParsedMessage::body()` as Unicode without a
separately reviewed decoding/display layer. P03b leaves P03a raw-byte behavior
unchanged. The standalone unstructured-header decoder returns bounded UTF-8,
but does not parse structured address fields or body charset parameters. It
preserves malformed encoded-word syntax as literal ASCII; syntactically valid
words with unsupported charsets or invalid decoded bytes return errors. A
caller must retain the raw field value and fall back to it on decoder errors so
malformed input cannot prevent message display. The helper rejects C0/C1 and
bidi formatting controls, but is not a complete UI sanitization path.

## Maintainer notes

- `message_format::parse(&[u8])` is a pure function with typed `ParseError`
  variants. `ParsedMessage` borrows the original message and body; `Header`
  owns only its bounded field-name and unfolded-value bytes.
- There is no storage format or native interface in this module. It uses only
  Rust standard-library types and does not access the filesystem or network.
- Run `cargo test --offline --locked --test message_format` for the parser
  integration fixtures. `sh scripts/check-offline.sh` runs the full offline
  graph, format, lint, build, test, and inventory checks.
- To extend support, add a bounded typed stage for a specific encoding or
  media subset, hand-authored expected-byte fixtures, negative cases, and an
  explicit row above. Never turn body bytes into display text with lossy UTF-8
  conversion or execute HTML/attachments.

MIME comments in the media-type and transfer-encoding token prefix are scanned iteratively, with maximum nesting depth 32; malformed or deeper comments are rejected. Comments cannot join split tokens. Parameter syntax/decoding remains outside P03a.
