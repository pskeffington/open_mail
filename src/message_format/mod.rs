//! Bounded, byte-preserving parsing for the P03a message subset.
//!
//! The parser validates message framing and the declared media/transfer type,
//! but it does not decode text. Returned body and header values are bytes and
//! must not be assumed to be display-ready Unicode.

use std::fmt;

pub const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_HEADER_BLOCK_BYTES: usize = 64 * 1024;
pub const MAX_PHYSICAL_HEADER_LINE_BYTES: usize = 998;
pub const MAX_HEADER_FIELDS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    CrLf,
    Lf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferEncoding {
    SevenBit,
    EightBit,
    Binary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    name: Vec<u8>,
    value: Vec<u8>,
}

impl Header {
    /// Original field-name bytes, excluding the colon.
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// Unfolded field-value bytes, including whitespace following the colon.
    /// No charset or encoded-word conversion has been performed.
    pub fn value(&self) -> &[u8] {
        &self.value
    }

    pub fn name_eq_ascii(&self, expected: &str) -> bool {
        self.name.eq_ignore_ascii_case(expected.as_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedMessage<'a> {
    raw: &'a [u8],
    headers: Vec<Header>,
    body: &'a [u8],
    line_ending: LineEnding,
    transfer_encoding: TransferEncoding,
}

impl<'a> ParsedMessage<'a> {
    /// The exact input byte sequence supplied to `parse`.
    pub fn raw(&self) -> &'a [u8] {
        self.raw
    }

    /// Ordered headers. Duplicate non-singleton fields are preserved.
    pub fn headers(&self) -> &[Header] {
        &self.headers
    }

    /// Body bytes after the header/body separator. No transfer or charset
    /// decoding has been performed.
    pub fn body(&self) -> &'a [u8] {
        self.body
    }

    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    pub fn transfer_encoding(&self) -> TransferEncoding {
        self.transfer_encoding
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    MessageTooLarge,
    HeaderBlockTooLarge,
    PhysicalHeaderLineTooLong,
    TooManyHeaders,
    MissingHeaderBodySeparator,
    MixedOrBareCarriageReturn,
    InvalidHeaderFieldName,
    InvalidHeaderValue,
    OrphanFoldedLine,
    DuplicateContentType,
    DuplicateTransferEncoding,
    UnsupportedContentType,
    InvalidMimeComment,
    UnsupportedTransferEncoding,
    InvalidSevenBitBody,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::MessageTooLarge => "message exceeds the configured byte limit",
            Self::HeaderBlockTooLarge => "header block exceeds the configured byte limit",
            Self::PhysicalHeaderLineTooLong => {
                "physical header line exceeds the configured byte limit"
            }
            Self::TooManyHeaders => "message has more header fields than the configured limit",
            Self::MissingHeaderBodySeparator => "message has no header/body separator",
            Self::MixedOrBareCarriageReturn => {
                "header block has a bare carriage return or mixed line endings"
            }
            Self::InvalidHeaderFieldName => "header field name is invalid",
            Self::InvalidHeaderValue => "header field value contains a prohibited control byte",
            Self::OrphanFoldedLine => "folded header line has no preceding field",
            Self::DuplicateContentType => "message has multiple Content-Type fields",
            Self::DuplicateTransferEncoding => {
                "message has multiple Content-Transfer-Encoding fields"
            }
            Self::UnsupportedContentType => "only text/plain messages are supported",
            Self::InvalidMimeComment => "MIME comment is malformed or exceeds the nesting limit",
            Self::UnsupportedTransferEncoding => {
                "message uses an unsupported content transfer encoding"
            }
            Self::InvalidSevenBitBody => "7bit body contains a byte above 0x7f",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ParseError {}

/// Parse the P03a subset without decoding or copying message/body bytes.
///
/// CRLF and LF-only header blocks are accepted, but a single message must use
/// one line-ending convention consistently throughout its header block.
/// Field folding removes the physical line break and keeps continuation
/// whitespace. The blank separator is included in the header-block limit.
pub fn parse(raw: &[u8]) -> Result<ParsedMessage<'_>, ParseError> {
    if raw.len() > MAX_MESSAGE_BYTES {
        return Err(ParseError::MessageTooLarge);
    }

    let mut headers: Vec<Header> = Vec::new();
    let mut cursor = 0usize;
    let mut line_ending = None;
    let body_start;

    loop {
        if cursor >= raw.len() {
            return Err(ParseError::MissingHeaderBodySeparator);
        }

        let newline = raw[cursor..].iter().position(|byte| *byte == b'\n');
        let Some(newline_offset) = newline else {
            if raw.len() > MAX_HEADER_BLOCK_BYTES {
                return Err(ParseError::HeaderBlockTooLarge);
            }
            return Err(ParseError::MissingHeaderBodySeparator);
        };
        let newline_index = cursor
            .checked_add(newline_offset)
            .ok_or(ParseError::HeaderBlockTooLarge)?;
        let (line_end, found_ending) = if newline_index > cursor && raw[newline_index - 1] == b'\r'
        {
            (newline_index - 1, LineEnding::CrLf)
        } else {
            (newline_index, LineEnding::Lf)
        };
        let next = newline_index
            .checked_add(1)
            .ok_or(ParseError::HeaderBlockTooLarge)?;

        if next > MAX_HEADER_BLOCK_BYTES {
            return Err(ParseError::HeaderBlockTooLarge);
        }
        match line_ending {
            Some(expected) if expected != found_ending => {
                return Err(ParseError::MixedOrBareCarriageReturn)
            }
            None => line_ending = Some(found_ending),
            _ => {}
        }

        let line = &raw[cursor..line_end];
        if line.len() > MAX_PHYSICAL_HEADER_LINE_BYTES {
            return Err(ParseError::PhysicalHeaderLineTooLong);
        }
        if line.contains(&b'\r') {
            return Err(ParseError::MixedOrBareCarriageReturn);
        }

        if line.is_empty() {
            body_start = next;
            break;
        }

        if line[0] == b' ' || line[0] == b'\t' {
            let Some(previous) = headers.last_mut() else {
                return Err(ParseError::OrphanFoldedLine);
            };
            validate_header_value(line)?;
            previous.value.extend_from_slice(line);
        } else {
            if headers.len() >= MAX_HEADER_FIELDS {
                return Err(ParseError::TooManyHeaders);
            }
            let Some(colon) = line.iter().position(|byte| *byte == b':') else {
                return Err(ParseError::InvalidHeaderFieldName);
            };
            let name = &line[..colon];
            if name.is_empty()
                || !name
                    .iter()
                    .all(|byte| (33..=126).contains(byte) && *byte != b':')
            {
                return Err(ParseError::InvalidHeaderFieldName);
            }
            let value = &line[colon + 1..];
            validate_header_value(value)?;
            headers.push(Header {
                name: name.to_vec(),
                value: value.to_vec(),
            });
        }

        cursor = next;
    }

    let ending = line_ending.ok_or(ParseError::MissingHeaderBodySeparator)?;
    let transfer_encoding = validate_content_headers(&headers, &raw[body_start..])?;

    Ok(ParsedMessage {
        raw,
        headers,
        body: &raw[body_start..],
        line_ending: ending,
        transfer_encoding,
    })
}

fn validate_header_value(value: &[u8]) -> Result<(), ParseError> {
    if value
        .iter()
        .any(|byte| (*byte < 0x20 && *byte != b'\t') || *byte == 0x7f)
    {
        return Err(ParseError::InvalidHeaderValue);
    }
    Ok(())
}

fn validate_content_headers(
    headers: &[Header],
    body: &[u8],
) -> Result<TransferEncoding, ParseError> {
    let mut content_type = None;
    let mut transfer_encoding = None;

    for header in headers {
        if header.name_eq_ascii("Content-Type") {
            if content_type.is_some() {
                return Err(ParseError::DuplicateContentType);
            }
            content_type = Some(header.value.as_slice());
        } else if header.name_eq_ascii("Content-Transfer-Encoding") {
            if transfer_encoding.is_some() {
                return Err(ParseError::DuplicateTransferEncoding);
            }
            transfer_encoding = Some(header.value.as_slice());
        }
    }

    if let Some(value) = content_type {
        // Consume tokens separately: removing comments must not join fragments
        // such as te(comment)xt into a valid media type.
        let value = skip_cfws(value)?;
        let Some(rest) = consume_ascii_token(value, b"text") else {
            return Err(ParseError::UnsupportedContentType);
        };
        let Some(rest) = skip_cfws(rest)?.strip_prefix(b"/") else {
            return Err(ParseError::UnsupportedContentType);
        };
        let Some(rest) = consume_ascii_token(skip_cfws(rest)?, b"plain") else {
            return Err(ParseError::UnsupportedContentType);
        };
        let rest = skip_cfws(rest)?;
        // Parameters remain opaque in P03a; a later stage validates them.
        if !rest.is_empty() && !rest.starts_with(b";") {
            return Err(ParseError::UnsupportedContentType);
        }
    }

    let encoding = if let Some(value) = transfer_encoding {
        let value = skip_cfws(value)?;
        let mut matched = None;
        for (token, encoding) in [
            (&b"7bit"[..], TransferEncoding::SevenBit),
            (&b"8bit"[..], TransferEncoding::EightBit),
            (&b"binary"[..], TransferEncoding::Binary),
        ] {
            if let Some(rest) = consume_ascii_token(value, token) {
                if skip_cfws(rest)?.is_empty() {
                    matched = Some(encoding);
                    break;
                }
            }
        }
        matched.ok_or(ParseError::UnsupportedTransferEncoding)?
    } else {
        TransferEncoding::SevenBit
    };

    if encoding == TransferEncoding::SevenBit && body.iter().any(|byte| *byte > 0x7f) {
        return Err(ParseError::InvalidSevenBitBody);
    }

    Ok(encoding)
}

// Header length is already bounded by MAX_HEADER_BLOCK_BYTES. Limit comment
// nesting separately, and scan iteratively so malicious nesting cannot recurse.
const MAX_MIME_COMMENT_DEPTH: usize = 32;

fn skip_cfws(mut value: &[u8]) -> Result<&[u8], ParseError> {
    loop {
        while value.first().is_some_and(|byte| matches!(*byte, b' ' | b'\t')) {
            value = &value[1..];
        }
        if value.first() != Some(&b'(') {
            return Ok(value);
        }
        value = &value[1..];
        let mut depth = 1;
        while depth != 0 {
            let Some((&byte, rest)) = value.split_first() else {
                return Err(ParseError::InvalidMimeComment);
            };
            value = rest;
            match byte {
                b'(' => {
                    depth += 1;
                    if depth > MAX_MIME_COMMENT_DEPTH {
                        return Err(ParseError::InvalidMimeComment);
                    }
                }
                b')' => depth -= 1,
                b'\\' => {
                    // A quoted-pair escapes exactly one byte inside a comment.
                    let Some((_, rest)) = value.split_first() else {
                        return Err(ParseError::InvalidMimeComment);
                    };
                    value = rest;
                }
                _ => {}
            }
        }
    }
}

fn consume_ascii_token<'a>(value: &'a [u8], token: &[u8]) -> Option<&'a [u8]> {
    let prefix = value.get(..token.len())?;
    if prefix.eq_ignore_ascii_case(token) {
        Some(&value[token.len()..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_crlf_message_and_preserves_raw_bytes() {
        let raw = b"From: sender@example.invalid\r\nSubject: sample\r\n\r\nhello\r\n";
        let parsed = parse(raw).expect("valid message");
        assert_eq!(parsed.raw(), raw);
        assert_eq!(parsed.body(), b"hello\r\n");
        assert_eq!(parsed.line_ending(), LineEnding::CrLf);
        assert_eq!(parsed.headers().len(), 2);
        assert_eq!(parsed.headers()[0].name(), b"From");
        assert_eq!(parsed.headers()[0].value(), b" sender@example.invalid");
        assert_eq!(parsed.headers()[1].value(), b" sample");
        assert_eq!(parsed.transfer_encoding(), TransferEncoding::SevenBit);
    }

    #[test]
    fn parses_hand_authored_binary_fixtures_without_decoding() {
        let basic = include_bytes!("../../fixtures/messages/p03a_basic.eml");
        let parsed = parse(basic).expect("synthetic 8bit fixture");
        assert_eq!(parsed.raw(), basic);
        assert_eq!(parsed.body(), b"hello caf\xc3\xa9\n");
        assert_eq!(parsed.transfer_encoding(), TransferEncoding::EightBit);

        let folded = include_bytes!("../../fixtures/messages/p03a_folded.eml");
        let parsed = parse(folded).expect("synthetic folded fixture");
        assert_eq!(parsed.headers()[0].value(), b" first\tcontinued");

        let lf_only = include_bytes!("../../fixtures/messages/p03a_lf_only.eml");
        let parsed = parse(lf_only).expect("synthetic LF fixture");
        assert_eq!(parsed.line_ending(), LineEnding::Lf);
        assert_eq!(parsed.body(), b"plain body\n");
    }

    #[test]
    fn preserves_duplicate_headers_in_source_order() {
        let parsed = parse(b"X-Tag: one\nX-Tag: two\n\nbody").expect("valid duplicate fields");
        assert_eq!(parsed.headers().len(), 2);
        assert_eq!(parsed.headers()[0].value(), b" one");
        assert_eq!(parsed.headers()[1].value(), b" two");
    }

    #[test]
    fn unfolds_without_losing_continuation_whitespace() {
        let parsed = parse(b"Subject: a\r\n  folded\r\n\tpart\r\n\r\nbody").expect("folded field");
        assert_eq!(parsed.headers()[0].value(), b" a  folded\tpart");
    }

    #[test]
    fn accepts_consistent_lf_only_headers() {
        let parsed = parse(b"Subject: lf\n\nbody").expect("LF-only header block");
        assert_eq!(parsed.line_ending(), LineEnding::Lf);
        assert_eq!(parsed.body(), b"body");
    }

    #[test]
    fn accepts_text_plain_parameters_and_identity_encodings() {
        let raw = b"Content-Type: Text/Plain; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n\xff";
        let parsed = parse(raw).expect("supported raw 8bit text");
        assert_eq!(parsed.body(), b"\xff");
        assert_eq!(parsed.transfer_encoding(), TransferEncoding::EightBit);

        for (value, expected) in [
            (&b"7bit"[..], TransferEncoding::SevenBit),
            (&b"8bit"[..], TransferEncoding::EightBit),
            (&b"binary"[..], TransferEncoding::Binary),
        ] {
            let mut message = b"Content-Transfer-Encoding: ".to_vec();
            message.extend_from_slice(value);
            message.extend_from_slice(b"\n\nbody");
            assert_eq!(
                parse(&message)
                    .expect("identity encoding")
                    .transfer_encoding(),
                expected
            );
        }
    }

    #[test]
    fn rejects_missing_separator_and_orphan_fold() {
        assert_eq!(
            parse(b"Subject: missing"),
            Err(ParseError::MissingHeaderBodySeparator)
        );
        assert_eq!(parse(b" folded\n\nbody"), Err(ParseError::OrphanFoldedLine));
    }

    #[test]
    fn rejects_mixed_or_bare_carriage_returns() {
        assert_eq!(
            parse(b"Subject: a\r\nOther: b\n\nbody"),
            Err(ParseError::MixedOrBareCarriageReturn)
        );
        assert_eq!(
            parse(b"Subject: a\rX: b\n\nbody"),
            Err(ParseError::MixedOrBareCarriageReturn)
        );
    }

    #[test]
    fn rejects_invalid_names_and_control_bytes_in_values() {
        for message in [
            &b": empty\n\nbody"[..],
            &b"Bad Name: value\n\nbody"[..],
            &b"Bad\tName: value\n\nbody"[..],
            &b"Missing colon\n\nbody"[..],
        ] {
            assert_eq!(parse(message), Err(ParseError::InvalidHeaderFieldName));
        }
        assert_eq!(
            parse(b"Subject: bad\x01value\n\nbody"),
            Err(ParseError::InvalidHeaderValue)
        );
    }

    #[test]
    fn rejects_duplicate_singleton_content_headers() {
        assert_eq!(
            parse(b"Content-Type: text/plain\ncontent-type: text/plain\n\nbody"),
            Err(ParseError::DuplicateContentType)
        );
        assert_eq!(
            parse(b"Content-Transfer-Encoding: 7bit\nContent-Transfer-Encoding: 8bit\n\nbody"),
            Err(ParseError::DuplicateTransferEncoding)
        );
    }

    #[test]
    fn rejects_unsupported_media_and_transfer_encodings() {
        assert_eq!(
            parse(b"Content-Type: text/html\n\nbody"),
            Err(ParseError::UnsupportedContentType)
        );
        assert_eq!(
            parse(b"Content-Type: multipart/mixed; boundary=x\n\nbody"),
            Err(ParseError::UnsupportedContentType)
        );
        assert_eq!(
            parse(b"Content-Transfer-Encoding: base64\n\nYm9keQ=="),
            Err(ParseError::UnsupportedTransferEncoding)
        );
    }

    #[test]
    fn validates_seven_bit_body_without_decoding_eight_bit_body() {
        assert_eq!(parse(b"\n\n\xff"), Err(ParseError::InvalidSevenBitBody));
        assert_eq!(
            parse(b"Content-Transfer-Encoding: 8bit\n\n\xff")
                .expect("8bit is preserved")
                .body(),
            b"\xff"
        );
    }

    #[test]
    fn enforces_message_header_line_and_field_limits() {
        assert_eq!(
            parse(&vec![b'x'; MAX_MESSAGE_BYTES + 1]),
            Err(ParseError::MessageTooLarge)
        );

        let mut max_line = b"X:".to_vec();
        max_line.extend(std::iter::repeat_n(
            b'a',
            MAX_PHYSICAL_HEADER_LINE_BYTES - 2,
        ));
        max_line.extend_from_slice(b"\n\nbody");
        assert!(parse(&max_line).is_ok());

        let mut long_line = b"X:".to_vec();
        long_line.extend(std::iter::repeat_n(
            b'a',
            MAX_PHYSICAL_HEADER_LINE_BYTES - 1,
        ));
        long_line.extend_from_slice(b"\n\nbody");
        assert_eq!(
            parse(&long_line),
            Err(ParseError::PhysicalHeaderLineTooLong)
        );

        let mut many_fields = Vec::new();
        for _ in 0..=MAX_HEADER_FIELDS {
            many_fields.extend_from_slice(b"X: y\n");
        }
        many_fields.extend_from_slice(b"\nbody");
        assert_eq!(parse(&many_fields), Err(ParseError::TooManyHeaders));

        let mut large_block = Vec::new();
        for _ in 0..80 {
            large_block.extend_from_slice(b"X:");
            large_block.extend(std::iter::repeat_n(
                b'a',
                MAX_PHYSICAL_HEADER_LINE_BYTES - 2,
            ));
            large_block.extend_from_slice(b"\n");
        }
        large_block.extend_from_slice(b"\nbody");
        assert_eq!(parse(&large_block), Err(ParseError::HeaderBlockTooLarge));
    }
}
