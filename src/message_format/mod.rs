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
/// Maximum input accepted by an individual transfer decoder.
pub const MAX_TRANSFER_INPUT_BYTES: usize = 20 * 1024 * 1024;
/// Maximum output accepted by an individual transfer decoder.
pub const MAX_DECODED_BODY_BYTES: usize = 12 * 1024 * 1024;
/// Maximum decoded unstructured header value, including surrounding ASCII text.
pub const MAX_DECODED_HEADER_BYTES: usize = MAX_HEADER_BLOCK_BYTES;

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
    InvalidContentDisposition,
    InvalidContentType,
    MissingMultipartBoundary,
    DuplicateMultipartBoundary,
    InvalidMultipartBoundary,
    InvalidMultipartDelimiter,
    MissingClosingDelimiter,
    UnexpectedAncestorDelimiter,
    MultipartNestingTooDeep,
    TooManyMultipartParts,
    MultipartHeadersTooLarge,
    MultipartBodyTooLarge,
    UnsupportedMultipartTransferEncoding,
}

/// Errors from bounded content-transfer decoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    InputTooLarge,
    OutputTooLarge,
    InvalidBase64,
    InvalidQuotedPrintable,
    InvalidEncodedWord,
    UnsupportedEncodedWordEncoding,
    UnsupportedTransferEncoding,
    UnsupportedCharset,
    InvalidCharsetData,
    InvalidTextControl,
    InvalidTextLineEnding,
    NoPreviewText,
    InvalidHeaderText,
    HeaderValueTooLarge,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InputTooLarge => "encoded body exceeds the configured byte limit",
            Self::OutputTooLarge => "decoded body exceeds the configured byte limit",
            Self::InvalidBase64 => "base64 body has invalid alphabet, padding, or line breaks",
            Self::InvalidQuotedPrintable => {
                "quoted-printable body has an invalid escape or line break"
            }
            Self::InvalidEncodedWord => "encoded header word is malformed or exceeds its limit",
            Self::UnsupportedEncodedWordEncoding => {
                "encoded header word uses an unsupported encoding"
            }
            Self::UnsupportedTransferEncoding => "text body uses an unsupported transfer encoding",
            Self::UnsupportedCharset => "data uses an unsupported character set",
            Self::InvalidCharsetData => "data is invalid for the declared character set",
            Self::InvalidTextControl => {
                "text body contains a prohibited control or bidi formatting character"
            }
            Self::InvalidTextLineEnding => "text body contains a bare carriage return",
            Self::NoPreviewText => "message has no supported inline plain-text body",
            Self::InvalidHeaderText => "unencoded header text is not valid ASCII",
            Self::HeaderValueTooLarge => "decoded header value exceeds the configured byte limit",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for DecodeError {}

mod multipart;
pub use multipart::{
    parse_mime, MimeDisposition, MimeDispositionKind, MimeFilenameError, MimeMediaType,
    MimeParameter, MimePart, MimeTransferEncoding, MAX_DECODED_FILENAME_BYTES,
    MAX_MULTIPART_BODY_BYTES, MAX_MULTIPART_DEPTH, MAX_MULTIPART_HEADER_BYTES, MAX_MULTIPART_PARTS,
};

/// Build bounded inert plain-text preview from a parsed MIME entity.
///
/// Transfer decoding precedes charset conversion. Only UTF-8, US-ASCII and
/// ISO-8859-1 are supported; missing charset follows the MIME US-ASCII default.
/// HTML, attachments, attached messages, remote resources and unknown
/// dispositions are never rendered. For multipart/alternative, the last
/// supported text/plain alternative is selected.
pub fn build_text_preview(part: &MimePart<'_>) -> Result<String, DecodeError> {
    multipart::build_text_preview(part)
}

/// Decode RFC 2047 encoded-words in an unstructured header field value.
///
/// Call only after field parsing and only for unstructured fields such as
/// Subject, Comments, or an extension field. Structured address and MIME
/// parameter syntax must be parsed before any encoded-word display decoding.
/// Supports B/Q encodings and UTF-8, US-ASCII, and ISO-8859-1 charsets. Returns
/// UTF-8 text and rejects raw non-ASCII text, unsupported encodings/charsets,
/// invalid decoded bytes, and values exceeding the header-block bound. Text
/// that only resembles an encoded-word but does not satisfy its syntax remains
/// literal ASCII, as required for interoperable display of malformed messages.
/// Callers should retain the original field value and fall back to it if this
/// function returns an error. The result rejects C0/C1 controls and bidi
/// formatting controls, but it is not a complete UI display-sanitization layer.
pub fn decode_unstructured_header_value(value: &[u8]) -> Result<String, DecodeError> {
    if value.len() > MAX_HEADER_BLOCK_BYTES {
        return Err(DecodeError::HeaderValueTooLarge);
    }
    let mut output = String::with_capacity(value.len());
    let mut cursor = 0usize;
    let mut previous_was_encoded = false;

    while cursor < value.len() {
        if value[cursor] == b' ' || value[cursor] == b'\t' {
            let start = cursor;
            while value
                .get(cursor)
                .is_some_and(|byte| matches!(*byte, b' ' | b'\t'))
            {
                cursor += 1;
            }
            if previous_was_encoded {
                if let Some((end, decoded)) = value
                    .get(cursor..)
                    .filter(|rest| rest.starts_with(b"=?"))
                    .and_then(|rest| decode_encoded_word(rest, 0).ok())
                    .filter(|(end, _)| {
                        cursor + end == value.len() || matches!(value[cursor + end], b' ' | b'\t')
                    })
                {
                    append_decoded_header_text(&mut output, &decoded)?;
                    cursor += end;
                    previous_was_encoded = true;
                    continue;
                }
            }
            append_ascii(&mut output, &value[start..cursor])?;
            previous_was_encoded = false;
            continue;
        }

        if value[cursor..].starts_with(b"=?") {
            if previous_was_encoded {
                append_ascii(&mut output, b"=?")?;
                cursor += 2;
                previous_was_encoded = false;
                continue;
            }
            match decode_encoded_word(value, cursor) {
                Ok((end, decoded)) if end == value.len() || matches!(value[end], b' ' | b'\t') => {
                    append_decoded_header_text(&mut output, &decoded)?;
                    cursor = end;
                    previous_was_encoded = true;
                    continue;
                }
                Ok(_) => {}
                Err(DecodeError::InvalidEncodedWord) => {}
                Err(
                    error @ (DecodeError::UnsupportedCharset
                    | DecodeError::UnsupportedEncodedWordEncoding
                    | DecodeError::InvalidCharsetData
                    | DecodeError::HeaderValueTooLarge),
                ) => {
                    let candidate_end = encoded_word_syntax_end(value, cursor);
                    if candidate_end
                        .is_some_and(|end| end == value.len() || matches!(value[end], b' ' | b'\t'))
                    {
                        return Err(error);
                    }
                }
                Err(_) => {}
            }
            append_ascii(&mut output, b"=?")?;
            cursor += 2;
            previous_was_encoded = false;
            continue;
        }

        let start = cursor;
        while cursor < value.len() && !matches!(value[cursor], b' ' | b'\t') {
            cursor += 1;
        }
        if cursor == start {
            return Err(DecodeError::InvalidHeaderText);
        }
        append_ascii(&mut output, &value[start..cursor])?;
        previous_was_encoded = false;
    }
    Ok(output)
}

fn decode_encoded_word(input: &[u8], start: usize) -> Result<(usize, Vec<u8>), DecodeError> {
    let max_end = start
        .checked_add(75)
        .filter(|end| *end <= input.len())
        .unwrap_or(input.len());
    let candidate = &input[start..max_end];
    if !candidate.starts_with(b"=?") {
        return Err(DecodeError::InvalidEncodedWord);
    }
    let charset_end = candidate[2..]
        .iter()
        .position(|byte| *byte == b'?')
        .map(|offset| offset + 2)
        .ok_or(DecodeError::InvalidEncodedWord)?;
    let encoding_start = charset_end + 1;
    let encoding_end = candidate[encoding_start..]
        .iter()
        .position(|byte| *byte == b'?')
        .map(|offset| offset + encoding_start)
        .ok_or(DecodeError::InvalidEncodedWord)?;
    let text_start = encoding_end + 1;
    let text_end = candidate[text_start..]
        .windows(2)
        .position(|bytes| bytes == b"?=")
        .map(|offset| offset + text_start)
        .ok_or(DecodeError::InvalidEncodedWord)?;
    let end = text_end + 2;
    if end > 75 || charset_end == 2 || encoding_end == encoding_start || text_end == text_start {
        return Err(DecodeError::InvalidEncodedWord);
    }

    let charset = &candidate[2..charset_end];
    let encoding = &candidate[encoding_start..encoding_end];
    let encoded_text = &candidate[text_start..text_end];
    if !valid_encoded_word_charset(charset)
        || !encoding.iter().copied().all(is_encoded_word_token_byte)
        || !encoded_text
            .iter()
            .all(|byte| (33..=126).contains(byte) && *byte != b'?')
    {
        return Err(DecodeError::InvalidEncodedWord);
    }

    let bytes = if encoding.eq_ignore_ascii_case(b"B") {
        if !encoded_text.len().is_multiple_of(4)
            || !encoded_text
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(*byte, b'+' | b'/' | b'='))
        {
            return Err(DecodeError::InvalidEncodedWord);
        }
        decode_base64(encoded_text).map_err(|_| DecodeError::InvalidEncodedWord)?
    } else if encoding.eq_ignore_ascii_case(b"Q") {
        decode_header_q(encoded_text)?
    } else {
        return Err(DecodeError::UnsupportedEncodedWordEncoding);
    };
    let utf8 = decode_charset(charset, &bytes)?;
    Ok((start + end, utf8))
}

fn encoded_word_syntax_end(input: &[u8], start: usize) -> Option<usize> {
    let candidate = input.get(start..start.checked_add(75)?.min(input.len()))?;
    let charset_end = candidate[2..].iter().position(|byte| *byte == b'?')? + 2;
    let encoding_start = charset_end + 1;
    let encoding_end = candidate
        .get(encoding_start..)?
        .iter()
        .position(|byte| *byte == b'?')?
        + encoding_start;
    let text_start = encoding_end + 1;
    let text_end = candidate
        .get(text_start..)?
        .windows(2)
        .position(|pair| pair == b"?=")?
        + text_start;
    let end = text_end + 2;
    if end <= 75 && charset_end > 2 && encoding_end > encoding_start && text_end > text_start {
        Some(start + end)
    } else {
        None
    }
}

fn decode_header_q(input: &[u8]) -> Result<Vec<u8>, DecodeError> {
    let mut output = Vec::with_capacity(input.len());
    let mut cursor = 0usize;
    while cursor < input.len() {
        match input[cursor] {
            b'_' => {
                output.push(b' ');
                cursor += 1;
            }
            b'=' => {
                let Some((&high, rest)) = input[cursor + 1..].split_first() else {
                    return Err(DecodeError::InvalidEncodedWord);
                };
                let Some(&low) = rest.first() else {
                    return Err(DecodeError::InvalidEncodedWord);
                };
                let (Some(high), Some(low)) = (hex_value(high), hex_value(low)) else {
                    return Err(DecodeError::InvalidEncodedWord);
                };
                output.push((high << 4) | low);
                cursor += 3;
            }
            byte => {
                output.push(byte);
                cursor += 1;
            }
        }
    }
    Ok(output)
}

fn is_encoded_word_token_byte(byte: u8) -> bool {
    (33..=126).contains(&byte)
        && !matches!(
            byte,
            b'(' | b')'
                | b'<'
                | b'>'
                | b'@'
                | b','
                | b';'
                | b':'
                | b'\\'
                | b'"'
                | b'/'
                | b'['
                | b']'
                | b'?'
                | b'.'
                | b'='
        )
}

fn valid_encoded_word_charset(charset: &[u8]) -> bool {
    let mut components = charset.split(|byte| *byte == b'*');
    let Some(name) = components.next() else {
        return false;
    };
    if name.is_empty() || !name.iter().copied().all(is_encoded_word_token_byte) {
        return false;
    }
    let Some(language) = components.next() else {
        return true;
    };
    if components.next().is_some() || language.is_empty() {
        return false;
    }
    let mut subtags = language.split(|byte| *byte == b'-');
    let Some(primary) = subtags.next() else {
        return false;
    };
    if !(1..=8).contains(&primary.len()) || !primary.iter().all(u8::is_ascii_alphabetic) {
        return false;
    }
    subtags
        .all(|subtag| (1..=8).contains(&subtag.len()) && subtag.iter().all(u8::is_ascii_alphabetic))
}

pub(crate) fn decode_charset(charset: &[u8], bytes: &[u8]) -> Result<Vec<u8>, DecodeError> {
    let base_charset = charset
        .split(|byte| *byte == b'*')
        .next()
        .unwrap_or(charset);
    if base_charset.eq_ignore_ascii_case(b"UTF-8") {
        std::str::from_utf8(bytes).map_err(|_| DecodeError::InvalidCharsetData)?;
        return Ok(bytes.to_vec());
    }
    if base_charset.eq_ignore_ascii_case(b"US-ASCII") || base_charset.eq_ignore_ascii_case(b"ASCII")
    {
        if !bytes.is_ascii() {
            return Err(DecodeError::InvalidCharsetData);
        }
        return Ok(bytes.to_vec());
    }
    if base_charset.eq_ignore_ascii_case(b"ISO-8859-1")
        || base_charset.eq_ignore_ascii_case(b"LATIN1")
    {
        let mut output = String::with_capacity(bytes.len());
        for byte in bytes {
            output.push(char::from(*byte));
        }
        return Ok(output.into_bytes());
    }
    Err(DecodeError::UnsupportedCharset)
}

fn append_ascii(output: &mut String, bytes: &[u8]) -> Result<(), DecodeError> {
    if !bytes.is_ascii()
        || bytes
            .iter()
            .any(|byte| (*byte < 0x20 && *byte != b'\t') || *byte == 0x7f)
    {
        return Err(DecodeError::InvalidHeaderText);
    }
    output.push_str(std::str::from_utf8(bytes).map_err(|_| DecodeError::InvalidHeaderText)?);
    check_header_output(output)
}

fn append_decoded_header_text(output: &mut String, bytes: &[u8]) -> Result<(), DecodeError> {
    let text = std::str::from_utf8(bytes).map_err(|_| DecodeError::InvalidCharsetData)?;
    if text
        .chars()
        .any(|character| {
            (character.is_control() && character != '\t')
                || matches!(character as u32, 0x061c | 0x200e..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069)
        })
    {
        return Err(DecodeError::InvalidCharsetData);
    }
    output.push_str(text);
    check_header_output(output)
}

fn check_header_output(output: &str) -> Result<(), DecodeError> {
    if output.len() > MAX_DECODED_HEADER_BYTES {
        return Err(DecodeError::HeaderValueTooLarge);
    }
    Ok(())
}

/// Decode strict MIME base64 into a bounded byte vector.
///
/// ASCII whitespace and other non-alphabet bytes are ignored as specified by
/// MIME. Noncanonical padding bits and alphabet data after padding are
/// rejected. Input and output have independent hard limits.
pub fn decode_base64(input: &[u8]) -> Result<Vec<u8>, DecodeError> {
    if input.len() > MAX_TRANSFER_INPUT_BYTES {
        return Err(DecodeError::InputTooLarge);
    }

    let mut output = Vec::with_capacity(input.len().min(MAX_DECODED_BODY_BYTES));
    let mut quartet = [0u8; 4];
    let mut quartet_len = 0usize;
    let mut saw_padding = false;
    let mut offset = 0usize;
    let mut padded = false;

    while offset < input.len() {
        let byte = input[offset];
        offset += 1;
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => 64,
            _ => continue,
        };
        if padded || (saw_padding && value != 64) {
            return Err(DecodeError::InvalidBase64);
        }
        quartet[quartet_len] = value;
        if value == 64 {
            saw_padding = true;
        }
        quartet_len += 1;
        if quartet_len == 4 {
            let [a, b, c, d] = quartet;
            if a >= 64 || b >= 64 || c == 64 && d != 64 {
                return Err(DecodeError::InvalidBase64);
            }
            let bytes = [
                (a << 2) | (b >> 4),
                (b << 4) | (c.min(63) >> 2),
                (c.min(63) << 6) | d.min(63),
            ];
            let produced = if c == 64 {
                1
            } else if d == 64 {
                2
            } else {
                3
            };
            if c == 64 && b & 0x0f != 0 || d == 64 && c & 0x03 != 0 {
                return Err(DecodeError::InvalidBase64);
            }
            if output
                .len()
                .checked_add(produced)
                .filter(|n| *n <= MAX_DECODED_BODY_BYTES)
                .is_none()
            {
                return Err(DecodeError::OutputTooLarge);
            }
            output.extend_from_slice(&bytes[..produced]);
            padded = produced != 3;
            saw_padding = false;
            quartet_len = 0;
        }
    }

    if quartet_len != 0 {
        return Err(DecodeError::InvalidBase64);
    }
    Ok(output)
}

/// Decode MIME quoted-printable into a bounded byte vector.
///
/// Hex escapes are strict and soft breaks must be CRLF. Bare CR/LF and
/// truncated escapes are rejected; encoded hard line lengths must not exceed
/// 76 bytes. Trailing transport padding is discarded from hard lines.
pub fn decode_quoted_printable(input: &[u8]) -> Result<Vec<u8>, DecodeError> {
    if input.len() > MAX_TRANSFER_INPUT_BYTES {
        return Err(DecodeError::InputTooLarge);
    }
    let mut output = Vec::with_capacity(input.len().min(MAX_DECODED_BODY_BYTES));
    let mut pending_whitespace = Vec::with_capacity(76);
    let mut line_len = 0usize;
    let mut offset = 0usize;
    while offset < input.len() {
        let byte = input[offset];
        match byte {
            b'=' => {
                let Some(&next) = input.get(offset + 1) else {
                    return Err(DecodeError::InvalidQuotedPrintable);
                };
                if next == b'\r' {
                    if input.get(offset + 2) != Some(&b'\n') || line_len > 75 {
                        return Err(DecodeError::InvalidQuotedPrintable);
                    }
                    flush_pending_whitespace(&mut output, &mut pending_whitespace)?;
                    offset += 3;
                    line_len = 0;
                    continue;
                }
                let Some(&third) = input.get(offset + 2) else {
                    return Err(DecodeError::InvalidQuotedPrintable);
                };
                let (Some(high), Some(low)) = (hex_value(next), hex_value(third)) else {
                    return Err(DecodeError::InvalidQuotedPrintable);
                };
                flush_pending_whitespace(&mut output, &mut pending_whitespace)?;
                push_decoded(&mut output, (high << 4) | low)?;
                offset += 3;
                line_len += 3;
            }
            b'\r' => {
                if input.get(offset + 1) != Some(&b'\n') || line_len > 76 {
                    return Err(DecodeError::InvalidQuotedPrintable);
                }
                pending_whitespace.clear();
                push_decoded(&mut output, b'\r')?;
                push_decoded(&mut output, b'\n')?;
                offset += 2;
                line_len = 0;
                continue;
            }
            b'\n' => return Err(DecodeError::InvalidQuotedPrintable),
            b' ' | b'\t' => {
                pending_whitespace.push(byte);
                offset += 1;
                line_len += 1;
            }
            33..=60 | 62..=126 => {
                flush_pending_whitespace(&mut output, &mut pending_whitespace)?;
                push_decoded(&mut output, byte)?;
                offset += 1;
                line_len += 1;
            }
            _ => return Err(DecodeError::InvalidQuotedPrintable),
        }
        if line_len > 76 {
            return Err(DecodeError::InvalidQuotedPrintable);
        }
    }
    Ok(output)
}

fn push_decoded(output: &mut Vec<u8>, byte: u8) -> Result<(), DecodeError> {
    if output.len() >= MAX_DECODED_BODY_BYTES {
        return Err(DecodeError::OutputTooLarge);
    }
    output.push(byte);
    Ok(())
}

fn flush_pending_whitespace(
    output: &mut Vec<u8>,
    pending: &mut Vec<u8>,
) -> Result<(), DecodeError> {
    if output
        .len()
        .checked_add(pending.len())
        .filter(|length| *length <= MAX_DECODED_BODY_BYTES)
        .is_none()
    {
        return Err(DecodeError::OutputTooLarge);
    }
    output.extend_from_slice(pending);
    pending.clear();
    Ok(())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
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
            Self::InvalidContentDisposition => "MIME Content-Disposition field is malformed",
            Self::InvalidContentType => "MIME Content-Type field is malformed",
            Self::MissingMultipartBoundary => "multipart Content-Type has no boundary parameter",
            Self::DuplicateMultipartBoundary => {
                "multipart Content-Type has multiple boundary parameters"
            }
            Self::InvalidMultipartBoundary => {
                "multipart boundary violates the configured syntax or length limits"
            }
            Self::InvalidMultipartDelimiter => {
                "multipart body has a malformed boundary delimiter line"
            }
            Self::MissingClosingDelimiter => "multipart body has no closing boundary delimiter",
            Self::UnexpectedAncestorDelimiter => {
                "nested multipart ended at an enclosing boundary before its own close"
            }
            Self::MultipartNestingTooDeep => "multipart nesting exceeds the configured depth limit",
            Self::TooManyMultipartParts => {
                "multipart entity exceeds the configured part-count limit"
            }
            Self::MultipartHeadersTooLarge => {
                "aggregate MIME part headers exceed the configured byte limit"
            }
            Self::MultipartBodyTooLarge => {
                "aggregate MIME leaf bodies exceed the configured byte limit"
            }
            Self::UnsupportedMultipartTransferEncoding => {
                "multipart entity uses an unsupported transfer encoding"
            }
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

    let (headers, body_start, ending) = parse_entity_headers(raw)?;
    let transfer_encoding = validate_content_headers(&headers, &raw[body_start..])?;

    Ok(ParsedMessage {
        raw,
        headers,
        body: &raw[body_start..],
        line_ending: ending,
        transfer_encoding,
    })
}

pub(crate) fn parse_entity_headers(
    raw: &[u8],
) -> Result<(Vec<Header>, usize, LineEnding), ParseError> {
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
    Ok((headers, body_start, ending))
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
        while value
            .first()
            .is_some_and(|byte| matches!(*byte, b' ' | b'\t'))
        {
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
