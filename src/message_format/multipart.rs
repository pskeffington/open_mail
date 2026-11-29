//! Bounded, byte-preserving MIME entity and multipart parsing.
//!
//! Body data is borrowed from the caller's original message. This module does
//! not decode transfer encodings, render HTML, or interpret attachment data.

use super::parse_entity_headers;
use super::{
    decode_base64, decode_quoted_printable, DecodeError, Header, ParseError,
    MAX_DECODED_BODY_BYTES, MAX_MESSAGE_BYTES,
};

pub const MAX_MULTIPART_DEPTH: usize = 8;
pub const MAX_MULTIPART_PARTS: usize = 64;
pub const MAX_MULTIPART_HEADER_BYTES: usize = 64 * 1024;
pub const MAX_MULTIPART_BODY_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MimeParameter {
    name: Vec<u8>,
    value: Vec<u8>,
}

impl MimeParameter {
    pub fn name(&self) -> &[u8] {
        &self.name
    }
    pub fn value(&self) -> &[u8] {
        &self.value
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MimeMediaType {
    type_: Vec<u8>,
    subtype: Vec<u8>,
    parameters: Vec<MimeParameter>,
}

impl MimeMediaType {
    pub fn type_(&self) -> &[u8] {
        &self.type_
    }
    pub fn subtype(&self) -> &[u8] {
        &self.subtype
    }
    pub fn parameters(&self) -> &[MimeParameter] {
        &self.parameters
    }
    pub fn parameter(&self, name: &[u8]) -> Option<&[u8]> {
        self.parameters
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| p.value.as_slice())
    }
}

impl MimeMediaType {
    fn is(&self, type_: &[u8], subtype: &[u8]) -> bool {
        self.type_.eq_ignore_ascii_case(type_) && self.subtype.eq_ignore_ascii_case(subtype)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MimeDispositionKind {
    Attachment,
    Inline,
    Other,
}

/// Parsed Content-Disposition. Parameter values remain raw bytes; in
/// particular, RFC 2231 extended values such as `filename*` are not decoded
/// and must never be used directly as filesystem paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MimeDisposition {
    kind: MimeDispositionKind,
    token: Vec<u8>,
    parameters: Vec<MimeParameter>,
}

impl MimeDisposition {
    pub fn kind(&self) -> MimeDispositionKind {
        self.kind
    }
    /// Original case-preserving disposition token, such as `attachment`.
    pub fn token(&self) -> &[u8] {
        &self.token
    }
    pub fn parameters(&self) -> &[MimeParameter] {
        &self.parameters
    }
    pub fn parameter(&self, name: &[u8]) -> Option<&[u8]> {
        self.parameters
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| p.value.as_slice())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MimeTransferEncoding {
    SevenBit,
    EightBit,
    Binary,
    Base64,
    QuotedPrintable,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MimePart<'a> {
    headers: Vec<Header>,
    media_type: MimeMediaType,
    transfer_encoding: MimeTransferEncoding,
    disposition: Option<MimeDisposition>,
    body: &'a [u8],
    children: Vec<MimePart<'a>>,
}

impl<'a> MimePart<'a> {
    pub fn headers(&self) -> &[Header] {
        &self.headers
    }
    pub fn media_type(&self) -> &MimeMediaType {
        &self.media_type
    }
    pub fn transfer_encoding(&self) -> MimeTransferEncoding {
        self.transfer_encoding
    }
    pub fn disposition(&self) -> Option<&MimeDisposition> {
        self.disposition.as_ref()
    }
    pub fn body(&self) -> &'a [u8] {
        self.body
    }
    pub fn children(&self) -> &[MimePart<'a>] {
        &self.children
    }
    pub fn is_multipart(&self) -> bool {
        self.media_type.type_.eq_ignore_ascii_case(b"multipart")
    }
}

#[derive(Clone, Copy)]
struct Budget {
    parts: usize,
    headers: usize,
    bodies: usize,
}

/// Parse a complete MIME entity while retaining all leaf body bytes as
/// borrowed slices of `raw`. The root entity is counted toward the limits.
pub fn parse_mime(raw: &[u8]) -> Result<MimePart<'_>, ParseError> {
    if raw.len() > MAX_MESSAGE_BYTES {
        return Err(ParseError::MessageTooLarge);
    }
    let mut budget = Budget {
        parts: 0,
        headers: 0,
        bodies: 0,
    };
    parse_entity(raw, 0, &mut budget, false)
}

fn parse_entity<'a>(
    raw: &'a [u8],
    depth: usize,
    budget: &mut Budget,
    digest_default: bool,
) -> Result<MimePart<'a>, ParseError> {
    if depth > MAX_MULTIPART_DEPTH {
        return Err(ParseError::MultipartNestingTooDeep);
    }
    budget.parts = budget
        .parts
        .checked_add(1)
        .ok_or(ParseError::TooManyMultipartParts)?;
    if budget.parts > MAX_MULTIPART_PARTS {
        return Err(ParseError::TooManyMultipartParts);
    }
    let (headers, body_start, _ending) = parse_entity_headers(raw)?;
    budget.headers = budget
        .headers
        .checked_add(body_start)
        .ok_or(ParseError::MultipartHeadersTooLarge)?;
    if budget.headers > MAX_MULTIPART_HEADER_BYTES {
        return Err(ParseError::MultipartHeadersTooLarge);
    }

    let content_type = unique_header(&headers, b"content-type")?;
    let media_type = if let Some(value) = content_type {
        parse_media_type(value)?
    } else if digest_default {
        MimeMediaType {
            type_: b"message".to_vec(),
            subtype: b"rfc822".to_vec(),
            parameters: Vec::new(),
        }
    } else {
        MimeMediaType {
            type_: b"text".to_vec(),
            subtype: b"plain".to_vec(),
            parameters: Vec::new(),
        }
    };
    let cte = unique_header(&headers, b"content-transfer-encoding")?
        .map(parse_transfer_encoding)
        .transpose()?
        .unwrap_or(MimeTransferEncoding::SevenBit);
    let disposition = unique_header(&headers, b"content-disposition")?
        .map(parse_disposition)
        .transpose()?;

    let is_multipart = media_type.type_.eq_ignore_ascii_case(b"multipart");
    if is_multipart
        && !matches!(
            cte,
            MimeTransferEncoding::SevenBit
                | MimeTransferEncoding::EightBit
                | MimeTransferEncoding::Binary
        )
    {
        return Err(ParseError::UnsupportedMultipartTransferEncoding);
    }
    let body = &raw[body_start..];
    let mut children = Vec::new();
    let leaf_body = if is_multipart {
        let boundary = media_type
            .parameter(b"boundary")
            .ok_or(ParseError::MissingMultipartBoundary)?;
        validate_boundary(boundary)?;
        let remaining = MAX_MULTIPART_PARTS.saturating_sub(budget.parts);
        let (ranges, close_end) = find_parts(body, boundary, remaining)?;
        let _ = close_end; // bytes after the closing delimiter are the opaque epilogue.
        let digest = media_type.subtype.eq_ignore_ascii_case(b"digest");
        for range in ranges {
            let part = parse_entity(&body[range], depth + 1, budget, digest)?;
            children.push(part);
        }
        &body[..0]
    } else {
        if cte == MimeTransferEncoding::SevenBit && body.iter().any(|byte| *byte > 0x7f) {
            return Err(ParseError::InvalidSevenBitBody);
        }
        budget.bodies = budget
            .bodies
            .checked_add(body.len())
            .ok_or(ParseError::MultipartBodyTooLarge)?;
        if budget.bodies > MAX_MULTIPART_BODY_BYTES {
            return Err(ParseError::MultipartBodyTooLarge);
        }
        body
    };
    Ok(MimePart {
        headers,
        media_type,
        transfer_encoding: cte,
        disposition,
        body: leaf_body,
        children,
    })
}

/// Select and decode an eligible plain-text leaf without rendering active content.
pub(crate) fn build_text_preview(part: &MimePart<'_>) -> Result<String, DecodeError> {
    decode_preview_candidate(part).ok_or(DecodeError::NoPreviewText)?
}

fn decode_preview_candidate(part: &MimePart<'_>) -> Option<Result<String, DecodeError>> {
    if part.media_type.is(b"text", b"plain") {
        if matches!(
            part.disposition.as_ref().map(MimeDisposition::kind),
            Some(MimeDispositionKind::Attachment | MimeDispositionKind::Other)
        ) {
            return None;
        }
        return Some(decode_text_leaf(part));
    }
    if !part.is_multipart() {
        return None;
    }
    if part.media_type.subtype.eq_ignore_ascii_case(b"alternative") {
        for child in part.children.iter().rev() {
            if let Some(result) = decode_preview_candidate(child) {
                if result.is_ok() {
                    return Some(result);
                }
            }
        }
        return None;
    }
    if part.media_type.subtype.eq_ignore_ascii_case(b"mixed") {
        return part.children.iter().find_map(decode_preview_candidate);
    }
    None
}

fn decode_text_leaf(part: &MimePart<'_>) -> Result<String, DecodeError> {
    if part.body.len() > super::MAX_TRANSFER_INPUT_BYTES {
        return Err(DecodeError::InputTooLarge);
    }
    let bytes = match part.transfer_encoding {
        MimeTransferEncoding::SevenBit
        | MimeTransferEncoding::EightBit
        | MimeTransferEncoding::Binary => part.body.to_vec(),
        MimeTransferEncoding::Base64 => decode_base64(part.body)?,
        MimeTransferEncoding::QuotedPrintable => decode_quoted_printable_for_preview(part.body)?,
        MimeTransferEncoding::Other => return Err(DecodeError::UnsupportedTransferEncoding),
    };
    if bytes.len() > MAX_DECODED_BODY_BYTES {
        return Err(DecodeError::OutputTooLarge);
    }
    let charset = part.media_type.parameter(b"charset").unwrap_or(b"US-ASCII");
    let text = decode_body_charset(charset, &bytes)?;
    validate_preview_line_endings(&text)?;
    validate_preview_text(&text)?;
    Ok(normalize_preview_lines(&text))
}

fn decode_body_charset(charset: &[u8], bytes: &[u8]) -> Result<String, DecodeError> {
    if charset.eq_ignore_ascii_case(b"UTF-8") {
        if bytes.len() > MAX_DECODED_BODY_BYTES {
            return Err(DecodeError::OutputTooLarge);
        }
        return std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| DecodeError::InvalidCharsetData);
    }
    if charset.eq_ignore_ascii_case(b"US-ASCII") {
        if !bytes.is_ascii() {
            return Err(DecodeError::InvalidCharsetData);
        }
        if bytes.len() > MAX_DECODED_BODY_BYTES {
            return Err(DecodeError::OutputTooLarge);
        }
        return String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidCharsetData);
    }
    if charset.eq_ignore_ascii_case(b"ISO-8859-1") {
        let expansion = bytes.iter().filter(|byte| **byte >= 0x80).count();
        let output_len = bytes
            .len()
            .checked_add(expansion)
            .ok_or(DecodeError::OutputTooLarge)?;
        if output_len > MAX_DECODED_BODY_BYTES {
            return Err(DecodeError::OutputTooLarge);
        }
        let mut text = String::with_capacity(output_len);
        for byte in bytes {
            text.push(char::from(*byte));
        }
        return Ok(text);
    }
    Err(DecodeError::UnsupportedCharset)
}

fn decode_quoted_printable_for_preview(input: &[u8]) -> Result<Vec<u8>, DecodeError> {
    if input.len() > super::MAX_TRANSFER_INPUT_BYTES {
        return Err(DecodeError::InputTooLarge);
    }
    if !input.contains(&b'\n') {
        return decode_quoted_printable(input);
    }
    let normalized_capacity = input
        .len()
        .checked_add(input.iter().filter(|byte| **byte == b'\n').count())
        .filter(|length| *length <= super::MAX_TRANSFER_INPUT_BYTES)
        .ok_or(DecodeError::InputTooLarge)?;
    let mut normalized = Vec::with_capacity(normalized_capacity);
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'\r' if input.get(i + 1) == Some(&b'\n') => {
                normalized.extend_from_slice(b"\r\n");
                i += 2;
            }
            b'\r' => return Err(DecodeError::InvalidQuotedPrintable),
            b'\n' => {
                normalized.extend_from_slice(b"\r\n");
                i += 1;
            }
            byte => {
                normalized.push(byte);
                i += 1;
            }
        }
    }
    decode_quoted_printable(&normalized)
}

fn validate_preview_line_endings(text: &str) -> Result<(), DecodeError> {
    let bytes = text.as_bytes();
    let mut saw_crlf = false;
    let mut saw_lf = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                if bytes.get(i + 1) != Some(&b'\n') {
                    return Err(DecodeError::InvalidTextLineEnding);
                }
                saw_crlf = true;
                i += 2;
            }
            b'\n' => {
                saw_lf = true;
                i += 1;
            }
            _ => i += 1,
        }
    }
    if saw_crlf && saw_lf {
        return Err(DecodeError::InvalidTextLineEnding);
    }
    Ok(())
}

fn validate_preview_text(text: &str) -> Result<(), DecodeError> {
    for ch in text.chars() {
        let n = ch as u32;
        if (n < 0x20 && !matches!(ch, '\t' | '\r' | '\n'))
            || (0x7f..=0x9f).contains(&n)
            || matches!(n, 0x061c | 0x200e..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069 | 0xfeff)
        {
            return Err(DecodeError::InvalidTextControl);
        }
    }
    Ok(())
}

fn normalize_preview_lines(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            output.push('\n');
        } else {
            output.push(ch);
        }
    }
    output
}

fn unique_header<'a>(headers: &'a [Header], name: &[u8]) -> Result<Option<&'a [u8]>, ParseError> {
    let mut found = None;
    for h in headers
        .iter()
        .filter(|h| h.name_eq_ascii(std::str::from_utf8(name).unwrap_or("")))
    {
        if found.is_some() {
            return Err(if name.eq_ignore_ascii_case(b"content-type") {
                ParseError::DuplicateContentType
            } else if name.eq_ignore_ascii_case(b"content-transfer-encoding") {
                ParseError::DuplicateTransferEncoding
            } else {
                ParseError::InvalidContentDisposition
            });
        }
        found = Some(h.value());
    }
    Ok(found)
}

fn parse_transfer_encoding(value: &[u8]) -> Result<MimeTransferEncoding, ParseError> {
    let value = skip_cfws(value)?;
    let end = value
        .iter()
        .position(|b| matches!(*b, b' ' | b'\t' | b'('))
        .unwrap_or(value.len());
    let token = &value[..end];
    if token.is_empty() || !skip_cfws(&value[end..])?.is_empty() {
        return Err(ParseError::UnsupportedTransferEncoding);
    }
    Ok(if token.eq_ignore_ascii_case(b"7bit") {
        MimeTransferEncoding::SevenBit
    } else if token.eq_ignore_ascii_case(b"8bit") {
        MimeTransferEncoding::EightBit
    } else if token.eq_ignore_ascii_case(b"binary") {
        MimeTransferEncoding::Binary
    } else if token.eq_ignore_ascii_case(b"base64") {
        MimeTransferEncoding::Base64
    } else if token.eq_ignore_ascii_case(b"quoted-printable") {
        MimeTransferEncoding::QuotedPrintable
    } else {
        MimeTransferEncoding::Other
    })
}

fn parse_media_type(value: &[u8]) -> Result<MimeMediaType, ParseError> {
    let mut p = Parser {
        input: value,
        pos: 0,
    };
    p.cfws()?;
    let type_ = p.token().ok_or(ParseError::InvalidContentType)?.to_vec();
    p.cfws()?;
    p.expect(b'/')?;
    p.cfws()?;
    let subtype = p.token().ok_or(ParseError::InvalidContentType)?.to_vec();
    let mut parameters = Vec::new();
    loop {
        p.cfws()?;
        if p.pos == value.len() {
            break;
        }
        p.expect(b';')?;
        p.cfws()?;
        let name = p.token().ok_or(ParseError::InvalidContentType)?.to_vec();
        p.cfws()?;
        p.expect(b'=')?;
        p.cfws()?;
        let parameter_value = if p.peek() == Some(b'"') {
            p.quoted()?
        } else {
            p.token().ok_or(ParseError::InvalidContentType)?.to_vec()
        };
        if name.eq_ignore_ascii_case(b"boundary")
            && parameters
                .iter()
                .any(|x: &MimeParameter| x.name.eq_ignore_ascii_case(b"boundary"))
        {
            return Err(ParseError::DuplicateMultipartBoundary);
        }
        if name.eq_ignore_ascii_case(b"charset")
            && parameters
                .iter()
                .any(|x: &MimeParameter| x.name.eq_ignore_ascii_case(b"charset"))
        {
            return Err(ParseError::InvalidContentType);
        }
        parameters.push(MimeParameter {
            name,
            value: parameter_value,
        });
    }
    Ok(MimeMediaType {
        type_,
        subtype,
        parameters,
    })
}

fn parse_disposition(value: &[u8]) -> Result<MimeDisposition, ParseError> {
    let mut p = Parser {
        input: value,
        pos: 0,
    };
    p.cfws()
        .map_err(|_| ParseError::InvalidContentDisposition)?;
    let token = p
        .token()
        .ok_or(ParseError::InvalidContentDisposition)?
        .to_vec();
    let kind = if token.eq_ignore_ascii_case(b"attachment") {
        MimeDispositionKind::Attachment
    } else if token.eq_ignore_ascii_case(b"inline") {
        MimeDispositionKind::Inline
    } else {
        MimeDispositionKind::Other
    };
    let mut parameters = Vec::new();
    loop {
        p.cfws()
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        if p.pos == value.len() {
            break;
        }
        p.expect(b';')
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        p.cfws()
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        let name = p
            .token()
            .ok_or(ParseError::InvalidContentDisposition)?
            .to_vec();
        p.cfws()
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        p.expect(b'=')
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        p.cfws()
            .map_err(|_| ParseError::InvalidContentDisposition)?;
        let parameter_value = if p.peek() == Some(b'"') {
            p.quoted()
                .map_err(|_| ParseError::InvalidContentDisposition)?
        } else {
            p.token()
                .ok_or(ParseError::InvalidContentDisposition)?
                .to_vec()
        };
        if parameters
            .iter()
            .any(|item: &MimeParameter| item.name.eq_ignore_ascii_case(&name))
        {
            return Err(ParseError::InvalidContentDisposition);
        }
        parameters.push(MimeParameter {
            name,
            value: parameter_value,
        });
    }
    Ok(MimeDisposition {
        kind,
        token,
        parameters,
    })
}

fn validate_boundary(b: &[u8]) -> Result<(), ParseError> {
    if b.is_empty() || b.len() > 70 || b.last() == Some(&b' ') {
        return Err(ParseError::InvalidMultipartBoundary);
    }
    if !b
        .iter()
        .all(|c| c.is_ascii_alphanumeric() || b"'()+_,-./:=? ".contains(c))
    {
        return Err(ParseError::InvalidMultipartBoundary);
    }
    Ok(())
}

fn find_parts(
    body: &[u8],
    boundary: &[u8],
    max_parts: usize,
) -> Result<(Vec<std::ops::Range<usize>>, usize), ParseError> {
    let mut result = Vec::with_capacity(max_parts.min(8));
    let mut active = None;
    let mut cursor = 0;
    let mut closed = false;
    while cursor <= body.len() {
        let line_end = body[cursor..]
            .iter()
            .position(|b| *b == b'\n')
            .map(|n| cursor + n);
        let actual_end = line_end.unwrap_or(body.len());
        let content_end =
            if line_end.is_some() && actual_end > cursor && body[actual_end - 1] == b'\r' {
                actual_end - 1
            } else {
                actual_end
            };
        let line = &body[cursor..content_end];
        if let Some(closing) = delimiter(line, boundary)? {
            if closing && active.is_none() && result.is_empty() {
                return Err(ParseError::InvalidMultipartDelimiter);
            }
            if let Some(start) = active.take() {
                // The CRLF/LF immediately before the delimiter belongs to framing.
                let end = cursor
                    .saturating_sub(if cursor >= 2 && body[cursor - 2..cursor] == *b"\r\n" {
                        2
                    } else if cursor > 0 && body[cursor - 1] == b'\n' {
                        1
                    } else {
                        0
                    })
                    .max(start);
                if result.len() >= max_parts {
                    return Err(ParseError::TooManyMultipartParts);
                }
                result.push(start..end);
            }
            if closing {
                closed = true;
                cursor = line_end.map_or(body.len(), |e| e + 1);
                break;
            }
            active = Some(line_end.map_or(body.len(), |e| e + 1));
        }
        match line_end {
            Some(end) => cursor = end + 1,
            None => break,
        }
    }
    if !closed {
        return Err(ParseError::MissingClosingDelimiter);
    }
    if active.is_some() {
        return Err(ParseError::InvalidMultipartDelimiter);
    }
    Ok((result, cursor))
}

// `None` means not a boundary line; malformed suffix lookalikes remain data.
fn delimiter(line: &[u8], boundary: &[u8]) -> Result<Option<bool>, ParseError> {
    if !line.starts_with(b"--") || !line[2..].starts_with(boundary) {
        return Ok(None);
    }
    let mut suffix = &line[2 + boundary.len()..];
    let closing = suffix.starts_with(b"--");
    if closing {
        suffix = &suffix[2..];
    }
    if suffix.iter().all(|b| matches!(*b, b' ' | b'\t')) {
        return Ok(Some(closing));
    }
    Ok(None)
}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}
impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }
    fn expect(&mut self, b: u8) -> Result<(), ParseError> {
        if self.peek() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(ParseError::InvalidContentType)
        }
    }
    fn token(&mut self) -> Option<&[u8]> {
        let start = self.pos;
        while self.peek().is_some_and(is_token) {
            self.pos += 1;
        }
        (self.pos > start).then_some(&self.input[start..self.pos])
    }
    fn cfws(&mut self) -> Result<(), ParseError> {
        loop {
            while self.peek().is_some_and(|b| matches!(b, b' ' | b'\t')) {
                self.pos += 1;
            }
            if self.peek() != Some(b'(') {
                return Ok(());
            }
            self.pos += 1;
            let mut depth = 1;
            while depth > 0 {
                let b = self.peek().ok_or(ParseError::InvalidMimeComment)?;
                self.pos += 1;
                match b {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    b'\\' => {
                        if self.peek().is_none() {
                            return Err(ParseError::InvalidMimeComment);
                        }
                        self.pos += 1;
                    }
                    _ => {}
                }
                if depth > 32 {
                    return Err(ParseError::InvalidMimeComment);
                }
            }
        }
    }
    fn quoted(&mut self) -> Result<Vec<u8>, ParseError> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let b = self.peek().ok_or(ParseError::InvalidContentType)?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let escaped = self.peek().ok_or(ParseError::InvalidContentType)?;
                    self.pos += 1;
                    out.push(escaped);
                }
                b'\r' | b'\n' | 0..=8 | 11..=31 | 127 => {
                    return Err(ParseError::InvalidContentType)
                }
                _ => out.push(b),
            }
        }
    }
}

fn is_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}
fn skip_cfws(bytes: &[u8]) -> Result<&[u8], ParseError> {
    let mut p = Parser {
        input: bytes,
        pos: 0,
    };
    p.cfws()?;
    Ok(&bytes[p.pos..])
}
