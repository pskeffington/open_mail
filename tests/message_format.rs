use open_mail::message_format::{
    parse, LineEnding, ParseError, TransferEncoding, MAX_HEADER_BLOCK_BYTES, MAX_HEADER_FIELDS,
    MAX_MESSAGE_BYTES, MAX_PHYSICAL_HEADER_LINE_BYTES,
};

#[test]
fn parses_hand_authored_fixtures_as_raw_bytes() {
    let basic = include_bytes!("../fixtures/messages/p03a_basic.eml");
    let parsed = parse(basic).expect("synthetic 8bit fixture");
    assert_eq!(parsed.raw(), basic);
    assert_eq!(parsed.body(), b"hello caf\xc3\xa9\n");
    assert_eq!(parsed.transfer_encoding(), TransferEncoding::EightBit);

    let folded = include_bytes!("../fixtures/messages/p03a_folded.eml");
    let parsed = parse(folded).expect("synthetic folded fixture");
    assert_eq!(parsed.headers()[0].value(), b" first\tcontinued");

    let lf_only = include_bytes!("../fixtures/messages/p03a_lf_only.eml");
    let parsed = parse(lf_only).expect("synthetic LF fixture");
    assert_eq!(parsed.line_ending(), LineEnding::Lf);
    assert_eq!(parsed.body(), b"plain body\n");
}

#[test]
fn preserves_duplicate_headers_and_field_order() {
    let parsed = parse(b"X-Tag: one\nSubject: sample\nX-Tag: two\n\nbody")
        .expect("non-singleton duplicates are preserved");
    assert_eq!(parsed.headers().len(), 3);
    assert_eq!(parsed.headers()[0].name(), b"X-Tag");
    assert_eq!(parsed.headers()[1].name(), b"Subject");
    assert_eq!(parsed.headers()[2].value(), b" two");
}

#[test]
fn rejects_malformed_and_unsupported_messages() {
    assert_eq!(
        parse(b"Subject: missing"),
        Err(ParseError::MissingHeaderBodySeparator)
    );
    assert_eq!(parse(b" folded\n\nbody"), Err(ParseError::OrphanFoldedLine));
    assert_eq!(
        parse(b"Subject: a\r\nOther: b\n\nbody"),
        Err(ParseError::MixedOrBareCarriageReturn)
    );
    assert_eq!(
        parse(b"Content-Type: text/html\n\nbody"),
        Err(ParseError::UnsupportedContentType)
    );
    assert_eq!(
        parse(b"Content-Transfer-Encoding: base64\n\nYm9keQ=="),
        Err(ParseError::UnsupportedTransferEncoding)
    );
}

#[test]
fn rejects_ambiguous_content_headers_and_invalid_seven_bit_body() {
    assert_eq!(
        parse(b"Content-Type: text/plain\ncontent-type: text/plain\n\nbody"),
        Err(ParseError::DuplicateContentType)
    );
    assert_eq!(
        parse(b"Content-Transfer-Encoding: 7bit\nContent-Transfer-Encoding: 8bit\n\nbody"),
        Err(ParseError::DuplicateTransferEncoding)
    );
    assert_eq!(parse(b"\n\n\xff"), Err(ParseError::InvalidSevenBitBody));
}

#[test]
fn enforces_resource_limits() {
    assert_eq!(
        parse(&vec![b'x'; MAX_MESSAGE_BYTES + 1]),
        Err(ParseError::MessageTooLarge)
    );

    let mut overlong = b"X:".to_vec();
    overlong.extend(std::iter::repeat_n(
        b'a',
        MAX_PHYSICAL_HEADER_LINE_BYTES - 1,
    ));
    overlong.extend_from_slice(b"\n\nbody");
    assert_eq!(parse(&overlong), Err(ParseError::PhysicalHeaderLineTooLong));

    let mut too_many = Vec::new();
    for _ in 0..=MAX_HEADER_FIELDS {
        too_many.extend_from_slice(b"X: y\n");
    }
    too_many.extend_from_slice(b"\nbody");
    assert_eq!(parse(&too_many), Err(ParseError::TooManyHeaders));

    let mut max_fields = Vec::new();
    for _ in 0..MAX_HEADER_FIELDS {
        max_fields.extend_from_slice(b"X: y\n");
    }
    max_fields.extend_from_slice(b"\nbody");
    assert_eq!(
        parse(&max_fields)
            .expect("maximum field count")
            .headers()
            .len(),
        MAX_HEADER_FIELDS
    );

    let mut oversized = Vec::new();
    for _ in 0..80 {
        oversized.extend_from_slice(b"X:");
        oversized.extend(std::iter::repeat_n(
            b'a',
            MAX_PHYSICAL_HEADER_LINE_BYTES - 2,
        ));
        oversized.extend_from_slice(b"\n");
    }
    oversized.extend_from_slice(b"\nbody");
    assert_eq!(parse(&oversized), Err(ParseError::HeaderBlockTooLarge));

    let mut max_header_block = Vec::new();
    for _ in 0..65 {
        max_header_block.extend_from_slice(b"X:");
        max_header_block.extend(std::iter::repeat_n(
            b'a',
            MAX_PHYSICAL_HEADER_LINE_BYTES - 2,
        ));
        max_header_block.extend_from_slice(b"\r\n");
    }
    max_header_block.extend_from_slice(b"X:");
    max_header_block.extend(std::iter::repeat_n(b'a', 530));
    max_header_block.extend_from_slice(b"\r\n\r\n");
    assert_eq!(max_header_block.len(), MAX_HEADER_BLOCK_BYTES);
    assert!(parse(&max_header_block).is_ok());

    let mut max_message = b"\n\n".to_vec();
    max_message.extend(std::iter::repeat_n(
        b'a',
        MAX_MESSAGE_BYTES - max_message.len(),
    ));
    assert_eq!(max_message.len(), MAX_MESSAGE_BYTES);
    assert!(parse(&max_message).is_ok());
}

#[test]
fn accepts_bounded_mime_comments_without_changing_raw_headers() {
    let raw = b"Content-Type: (lead) TeXt (a;b)/(nested (x)) Plain (tail); charset=utf-8\r\nContent-Transfer-Encoding: (a\\)b) 7bit (identity)\r\n\r\nbody";
    let parsed = parse(raw).expect("valid MIME comments");
    assert_eq!(parsed.raw(), raw);
    assert_eq!(parsed.body(), b"body");
    assert_eq!(parsed.transfer_encoding(), TransferEncoding::SevenBit);
    assert_eq!(
        parsed.headers()[0].value(),
        b" (lead) TeXt (a;b)/(nested (x)) Plain (tail); charset=utf-8"
    );
}

#[test]
fn rejects_malformed_comments_and_split_tokens() {
    assert_eq!(
        parse(b"Content-Type: text/plain (unclosed\n\nbody"),
        Err(ParseError::InvalidMimeComment)
    );
    assert_eq!(
        parse(b"Content-Type: te(x)xt/plain\n\nbody"),
        Err(ParseError::UnsupportedContentType)
    );
    assert_eq!(
        parse(b"Content-Transfer-Encoding: 7(x)bit\n\nbody"),
        Err(ParseError::UnsupportedTransferEncoding)
    );
    let mut raw = b"Content-Transfer-Encoding: 7bit ".to_vec();
    raw.extend(std::iter::repeat_n(b'(', 33));
    raw.extend(std::iter::repeat_n(b')', 33));
    raw.extend_from_slice(b"\n\nbody");
    assert_eq!(parse(&raw), Err(ParseError::InvalidMimeComment));
}
