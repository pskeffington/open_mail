# Message format support

The current P03a parser validates a small header/plain-body subset. It is a
byte parser, not a MIME decoder or a complete RFC 5322 implementation. See
`src/message_format/` and `evidence/P03a.md` for the exact contract and
verification evidence.

| Input | P03a behavior |
|---|---|
| Header line endings | Consistent CRLF or LF-only within the header block; mixed endings and bare carriage returns are rejected |
| Header fields | Order and duplicate non-singleton fields are preserved; duplicate `Content-Type` and `Content-Transfer-Encoding` fields are rejected as ambiguous; field names are validated; folded lines are unfolded by removing the line break and keeping continuation whitespace |
| Header values and body | Exposed as bytes; no lossy conversion, charset conversion, or display-safety guarantee |
| Content-Type | Missing or `text/plain` (case-insensitive; parameters retained but not interpreted; bounded comments and CFWS supported around media-type tokens) |
| Content-Transfer-Encoding | Missing, `7bit`, `8bit`, or `binary`; bounded comments and CFWS around the token; bytes are not transformed |
| `7bit` body | Bytes above `0x7f` are rejected |
| Encoded words, charsets, base64, quoted-printable, multipart, HTML | Unsupported; parse returns an explicit error for unsupported media/transfer encodings |

Limits: 8 MiB total input, 64 KiB header block including the separator, 998
bytes per physical header line excluding its line ending, and 256 fields. These
are defensive parser limits, not performance targets. Header values allow
horizontal tab and high bytes but reject other ASCII controls and DEL. The
parser preserves the original input slice so callers can retain exact raw
message bytes.

Do not render `Header::value()` or `ParsedMessage::body()` as Unicode without a
separately reviewed decoding/display layer. P03b may add bounded transfer and
charset decoding; it must not change P03a's raw-byte behavior silently.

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
