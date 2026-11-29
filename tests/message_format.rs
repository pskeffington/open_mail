use open_mail::message_format::{
    build_text_preview, decode_base64, decode_quoted_printable, decode_unstructured_header_value,
    parse, parse_mime, DecodeError, LineEnding, MimeDispositionKind, MimeFilenameError,
    MimeTransferEncoding, ParseError, TransferEncoding, MAX_DECODED_BODY_BYTES,
    MAX_HEADER_BLOCK_BYTES, MAX_HEADER_FIELDS, MAX_MESSAGE_BYTES, MAX_MULTIPART_DEPTH,
    MAX_MULTIPART_PARTS, MAX_PHYSICAL_HEADER_LINE_BYTES, MAX_TRANSFER_INPUT_BYTES,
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

#[test]
fn decodes_synthetic_base64_fixture_to_exact_bytes() {
    let raw = include_bytes!("../fixtures/messages/p03b_base64.eml");
    let body = raw
        .windows(2)
        .position(|bytes| bytes == b"\n\n")
        .expect("separator");
    let body = &raw[body + 2..];
    assert_eq!(
        decode_base64(body).expect("strict base64 body"),
        b"Hello caf\xc3\xa9\n"
    );
}

#[test]
fn decodes_synthetic_quoted_printable_fixture_to_exact_bytes() {
    let raw = include_bytes!("../fixtures/messages/p03b_qp.eml");
    let body = raw
        .windows(2)
        .position(|bytes| bytes == b"\n\n")
        .expect("separator");
    let body = &raw[body + 2..];
    assert_eq!(
        decode_quoted_printable(body).expect("strict quoted-printable body"),
        b"Hello caf\xc3\xa9\nsoftbreak"
    );
}

#[test]
fn parses_multipart_without_copying_or_decoding_leaf_bodies() {
    let raw = b"Content-Type: multipart/mixed; boundary=\"mix boundary\"\r\n\r\npre\r\n--mix boundary\r\nContent-Type: text/plain\r\nContent-Transfer-Encoding: base64\r\n\r\nSGk=\r\n--mix boundary\r\nContent-Type: application/octet-stream\r\nContent-Transfer-Encoding: x-custom\r\n\r\n\0\xff\r\n--mix boundary--\r\nepi";
    let root = parse_mime(raw).expect("bounded multipart entity");
    assert!(root.is_multipart());
    assert_eq!(root.children().len(), 2);
    assert_eq!(root.children()[0].body(), b"SGk=");
    assert_eq!(
        root.children()[0].transfer_encoding(),
        MimeTransferEncoding::Base64
    );
    assert_eq!(root.children()[1].body(), b"\0\xff");
    assert_eq!(
        root.children()[1].transfer_encoding(),
        MimeTransferEncoding::Other
    );
    let start = raw.as_ptr() as usize;
    let body = root.children()[1].body().as_ptr() as usize;
    assert!((start..start + raw.len()).contains(&body));
}

#[test]
fn exposes_typed_content_disposition_and_preserves_raw_extended_parameters() {
    let root = parse_mime(
        b"Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Disposition: AtTaChMeNt; filename=\"report.txt\"; filename*=UTF-8''%E2%82%AC.txt\n\nbytes\n--b--\n",
    )
    .expect("valid disposition metadata");
    let disposition = root.children()[0]
        .disposition()
        .expect("disposition exposed");
    assert_eq!(disposition.kind(), MimeDispositionKind::Attachment);
    assert_eq!(disposition.token(), b"AtTaChMeNt");
    assert_eq!(disposition.parameter(b"FILENAME"), Some(&b"report.txt"[..]));
    assert_eq!(
        disposition.parameter(b"filename*"),
        Some(&b"UTF-8''%E2%82%AC.txt"[..])
    );
    assert_eq!(disposition.decoded_filename(), Ok(Some("€.txt".to_owned())));
    assert_eq!(root.children()[0].body(), b"bytes");
}

#[test]
fn decodes_bounded_rfc2231_filename_continuations_for_display() {
    let root = parse_mime(b"Content-Disposition: attachment; filename*0*=UTF-8''caf%C3; filename*1*=%A9; filename*2=.txt\n\nbody").unwrap();
    assert_eq!(
        root.disposition().unwrap().decoded_filename(),
        Ok(Some("café.txt".to_owned()))
    );

    let root = parse_mime(b"Content-Disposition: attachment; filename=legacy.txt; filename*=ISO-8859-1''caf%E9.txt\n\nbody").unwrap();
    assert_eq!(
        root.disposition().unwrap().decoded_filename(),
        Ok(Some("café.txt".to_owned()))
    );

    let root =
        parse_mime(b"Content-Disposition: attachment; filename*0=plain; filename*1=.txt\n\nbody")
            .unwrap();
    assert_eq!(
        root.disposition().unwrap().decoded_filename(),
        Ok(Some("plain.txt".to_owned()))
    );

    let root = parse_mime(
        b"Content-Disposition: attachment; filename*0=\"plain \"; filename*1*=caf\n\nbody",
    )
    .unwrap();
    assert_eq!(
        root.disposition().unwrap().decoded_filename(),
        Ok(Some("plain caf".to_owned()))
    );

    let root = parse_mime(
        b"Content-Disposition: attachment; filename*0=plain; filename*1*=%C3%A9\n\nbody",
    )
    .unwrap();
    assert_eq!(
        root.disposition().unwrap().decoded_filename(),
        Err(MimeFilenameError::InvalidData)
    );
}

#[test]
fn rejects_malformed_ambiguous_or_unsafe_rfc2231_filenames() {
    for (value, expected) in [
        (&b"UTF-8''bad%Q0"[..], MimeFilenameError::Malformed),
        (&b"UTF-8''%E2%82"[..], MimeFilenameError::InvalidData),
        (
            &b"X-UNKNOWN''name"[..],
            MimeFilenameError::UnsupportedCharset,
        ),
        (&b"UTF-8''%00name"[..], MimeFilenameError::InvalidControl),
        (
            &b"UTF-8''%E2%80%AEtxt"[..],
            MimeFilenameError::InvalidControl,
        ),
    ] {
        let mut raw = b"Content-Disposition: attachment; filename*=".to_vec();
        raw.extend_from_slice(value);
        raw.extend_from_slice(b"\n\nbody");
        let part = parse_mime(&raw).unwrap();
        assert_eq!(
            part.disposition().unwrap().decoded_filename(),
            Err(expected)
        );
    }

    for raw in [
        &b"Content-Disposition: attachment; filename*0*=UTF-8''part; filename*2*=gap\n\nbody"[..],
        &b"Content-Disposition: attachment; filename*0*=UTF-8''part; filename*00*=duplicate\n\nbody"[..],
        &b"Content-Disposition: attachment; filename*=UTF-8''one; filename*0*=UTF-8''two\n\nbody"[..],
    ] {
        let part = parse_mime(raw).unwrap();
        assert!(matches!(
            part.disposition().unwrap().decoded_filename(),
            Err(MimeFilenameError::Malformed | MimeFilenameError::Ambiguous)
        ));
    }

    let part = parse_mime(b"Content-Disposition: attachment; filename=raw%0Aname\n\nbody").unwrap();
    assert_eq!(
        part.disposition().unwrap().decoded_filename(),
        Ok(Some("raw%0Aname".to_owned()))
    );

    let mut raw = b"Content-Disposition: attachment; filename*0*=UTF-8''".to_vec();
    raw.extend(std::iter::repeat_n(b'a', 900));
    for index in 1..5 {
        raw.extend_from_slice(format!("\n\t; filename*{index}*=").as_bytes());
        raw.extend(std::iter::repeat_n(b'a', 900));
    }
    raw.extend_from_slice(b"\n\nbody");
    let part = parse_mime(&raw).unwrap();
    assert_eq!(
        part.disposition().unwrap().decoded_filename(),
        Err(MimeFilenameError::TooLarge)
    );
}

#[test]
fn classifies_inline_and_retains_unknown_disposition_tokens() {
    let inline = parse_mime(b"Content-Disposition: INLINE\n\ncontent").expect("inline entity");
    let disposition = inline.disposition().unwrap();
    assert_eq!(disposition.kind(), MimeDispositionKind::Inline);
    assert_eq!(disposition.token(), b"INLINE");

    let other = parse_mime(b"Content-Disposition: form-data; name=upload\n\ncontent")
        .expect("extension disposition");
    let disposition = other.disposition().unwrap();
    assert_eq!(disposition.kind(), MimeDispositionKind::Other);
    assert_eq!(disposition.token(), b"form-data");
    assert_eq!(disposition.parameter(b"name"), Some(&b"upload"[..]));
}

#[test]
fn rejects_ambiguous_or_malformed_content_disposition() {
    for raw in [
        &b"Content-Disposition: attachment; filename=one; FILENAME=two\n\nbody"[..],
        &b"Content-Disposition: attachment\nContent-Disposition: inline\n\nbody"[..],
        &b"Content-Disposition: attachment; filename=\"unterminated\n\nbody"[..],
        &b"Content-Disposition: attachment; filename*=\n\nbody"[..],
    ] {
        assert_eq!(parse_mime(raw), Err(ParseError::InvalidContentDisposition));
    }
}

#[test]
fn bounds_disposition_parameter_storage_by_existing_header_limit() {
    let mut raw = b"Content-Disposition: attachment; filename=\"".to_vec();
    raw.extend(std::iter::repeat_n(b'x', MAX_PHYSICAL_HEADER_LINE_BYTES));
    raw.extend_from_slice(b"\"\n\nbody");
    assert_eq!(parse_mime(&raw), Err(ParseError::PhysicalHeaderLineTooLong));
}

#[test]
fn previews_supported_plain_text_charsets_and_transfer_encodings() {
    assert_eq!(
        build_text_preview(
            &parse_mime(b"Content-Type: text/plain; charset=utf-8\nContent-Transfer-Encoding: 8bit\n\nhello \xc3\xa9\r\n").unwrap()
        ),
        Ok("hello é\n".to_string())
    );
    assert_eq!(
        build_text_preview(
            &parse_mime(b"Content-Type: text/plain; charset=us-ascii\n\nASCII\n").unwrap()
        ),
        Ok("ASCII\n".to_string())
    );
    assert_eq!(
        build_text_preview(
            &parse_mime(b"Content-Type: text/plain; charset=iso-8859-1\nContent-Transfer-Encoding: 8bit\n\n\xe9").unwrap()
        ),
        Ok("é".to_string())
    );
    assert_eq!(build_text_preview(&parse_mime(b"Content-Type: text/plain; charset=utf-8\nContent-Transfer-Encoding: base64\n\nY2Fmw6kK\n\n").unwrap()), Ok("café\n".to_string()));
    assert_eq!(build_text_preview(&parse_mime(b"Content-Type: text/plain; charset=utf-8\nContent-Transfer-Encoding: quoted-printable\n\ncaf=C3=A9\nsoft=\nbreak\n\n").unwrap()), Ok("café\nsoftbreak\n\n".to_string()));
}

#[test]
fn selects_last_supported_alternative_and_skips_attachments_and_html() {
    let root = parse_mime(b"Content-Type: multipart/alternative; boundary=b\n\n--b\nContent-Type: text/plain\n\nfirst\n--b\nContent-Type: text/html\n\n<script>ignored</script>\n--b\nContent-Type: text/plain; charset=utf-8\n\nlast\n--b--\n").unwrap();
    assert_eq!(build_text_preview(&root), Ok("last".to_string()));

    let fallback = parse_mime(b"Content-Type: multipart/alternative; boundary=b\n\n--b\nContent-Type: text/plain; charset=utf-8\n\nvalid fallback\n--b\nContent-Type: text/plain; charset=x-unsupported\n\nunsupported preferred\n--b--\n").unwrap();
    assert_eq!(
        build_text_preview(&fallback),
        Ok("valid fallback".to_string())
    );

    let root = parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Disposition: attachment; filename=x.txt\nContent-Type: text/plain\n\nattached\n--b\nContent-Type: text/plain\n\ninline body\n\n--b--\n").unwrap();
    assert_eq!(build_text_preview(&root), Ok("inline body\n".to_string()));

    let root = parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Disposition: form-data; name=message\nContent-Type: text/plain\n\nunknown disposition\n--b\nContent-Type: text/plain\n\ninline body\n--b--\n").unwrap();
    assert_eq!(build_text_preview(&root), Ok("inline body".to_owned()));

    for content_type in [b"digest".as_slice(), b"signed", b"report", b"unknown"] {
        let mut raw = b"Content-Type: multipart/".to_vec();
        raw.extend_from_slice(content_type);
        raw.extend_from_slice(
            b"; boundary=b\n\n--b\nContent-Type: text/plain\n\nnot selected\n--b--\n",
        );
        let part = parse_mime(&raw).unwrap();
        assert_eq!(build_text_preview(&part), Err(DecodeError::NoPreviewText));
    }

    let related_default = parse_mime(b"Content-Type: multipart/related; boundary=b; type=\"text/html\"\n\n--b\nContent-Type: text/html\n\nroot html\n--b\nContent-Type: text/plain\n\nresource text\n--b--\n").unwrap();
    assert_eq!(
        build_text_preview(&related_default),
        Err(DecodeError::NoPreviewText)
    );

    let related_start = parse_mime(b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=\"<root@example.test>\"\n\n--b\nContent-ID: <resource@example.test>\nContent-Type: text/plain\n\nresource text\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nselected root\n--b--\n").unwrap();
    assert_eq!(
        build_text_preview(&related_start),
        Ok("selected root".to_owned())
    );

    let related_default = parse_mime(b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"\n\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nfirst root\n--b\nContent-ID: <resource@example.test>\nContent-Type: text/plain\n\nresource text\n--b--\n").unwrap();
    assert_eq!(
        build_text_preview(&related_default),
        Ok("first root".to_owned())
    );

    for raw in [
        &b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=\"<missing@example.test>\"\n\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nnot root\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=malformed\n\n--b\nContent-Type: text/plain\n\nnot root\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=\"<root@example.test>\"\n\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nfirst\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nsecond\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=\"<root@example.test>\"; START=\"<other@example.test>\"\n\n--b\nContent-ID: <root@example.test>\nContent-Type: text/plain\n\nambiguous\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b; type=\"text/html\"\n\n--b\nContent-Type: text/plain\n\nwrong related type\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b\n\n--b\nContent-Type: text/plain\n\nmissing required type\n--b--\n"[..],
        &b"Content-Type: multipart/related; boundary=b; type=\"text/plain\"; start=\"<a..b@example.test>\"\n\n--b\nContent-ID: <a..b@example.test>\nContent-Type: text/plain\n\nmalformed id\n--b--\n"[..],
    ] {
        let related = parse_mime(raw).unwrap();
        assert_eq!(build_text_preview(&related), Err(DecodeError::NoPreviewText));
    }

    let html = parse_mime(b"Content-Type: text/html\n\n<b>not rendered</b>").unwrap();
    assert_eq!(build_text_preview(&html), Err(DecodeError::NoPreviewText));
}

#[test]
fn preview_fails_closed_on_bad_charset_controls_and_transfer_encoding() {
    for (raw, expected) in [
        (
            &b"Content-Type: text/plain; charset=utf-8\nContent-Transfer-Encoding: 8bit\n\n\xff"[..],
            DecodeError::InvalidCharsetData,
        ),
        (
            &b"Content-Type: text/plain; charset=us-ascii\nContent-Transfer-Encoding: 8bit\n\n\xff"
                [..],
            DecodeError::InvalidCharsetData,
        ),
        (
            &b"Content-Type: text/plain; charset=x-unknown\n\nbody"[..],
            DecodeError::UnsupportedCharset,
        ),
        (
            &b"Content-Type: text/plain; charset=UTF-8*en\n\nbody"[..],
            DecodeError::UnsupportedCharset,
        ),
        (
            &b"Content-Type: text/plain; charset=LATIN1\n\nbody"[..],
            DecodeError::UnsupportedCharset,
        ),
        (
            &b"Content-Type: text/plain\nContent-Transfer-Encoding: 8bit\n\nline\0break"[..],
            DecodeError::InvalidTextControl,
        ),
        (
            &b"Content-Type: text/plain\n\nabc\rdef"[..],
            DecodeError::InvalidTextLineEnding,
        ),
        (
            &b"Content-Type: text/plain\nContent-Transfer-Encoding: x-unknown\n\nbody"[..],
            DecodeError::UnsupportedTransferEncoding,
        ),
    ] {
        assert_eq!(build_text_preview(&parse_mime(raw).unwrap()), Err(expected));
    }
}

#[test]
fn preview_enforces_declared_charset_and_decoded_output_limit() {
    assert_eq!(
        parse_mime(b"Content-Type: text/plain; charset=utf-8; CHARSET=us-ascii\n\nbody"),
        Err(ParseError::InvalidContentType)
    );
    let mut over_limit = b"Content-Type: text/plain; charset=utf-8\n\n".to_vec();
    over_limit.extend(std::iter::repeat_n(b'a', MAX_MESSAGE_BYTES));
    assert_eq!(parse_mime(&over_limit), Err(ParseError::MessageTooLarge));
    let mut ascii_latin1 =
        b"Content-Type: text/plain; charset=iso-8859-1\nContent-Transfer-Encoding: 8bit\n\n"
            .to_vec();
    ascii_latin1.extend(std::iter::repeat_n(b'a', 7 * 1024 * 1024));
    let part = parse_mime(&ascii_latin1).expect("ASCII body remains below message cap");
    assert_eq!(build_text_preview(&part).unwrap().len(), 7 * 1024 * 1024);

    let mut latin1 =
        b"Content-Type: text/plain; charset=iso-8859-1\nContent-Transfer-Encoding: 8bit\n\n"
            .to_vec();
    latin1.extend(std::iter::repeat_n(0xe9, MAX_DECODED_BODY_BYTES / 2 + 1));
    let part = parse_mime(&latin1).expect("message remains below input cap");
    assert_eq!(build_text_preview(&part), Err(DecodeError::OutputTooLarge));
}

#[test]
fn parses_nested_multipart_and_lf_delimiters() {
    let raw = b"Content-Type: multipart/mixed; boundary=o\n\n--o\nContent-Type: multipart/alternative; boundary=i\n\n--i\n\nplain\n--i--\n--o--\n";
    let root = parse_mime(raw).expect("nested LF-only entities");
    assert_eq!(root.children().len(), 1);
    assert_eq!(root.children()[0].children().len(), 1);
    assert_eq!(root.children()[0].children()[0].body(), b"plain");
}

#[test]
fn parses_empty_parts_and_rejects_bare_cr_boundary_terminators() {
    let root = parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\n\n\n--b--\n")
        .expect("empty entity has a header/body separator");
    assert_eq!(root.children().len(), 1);
    assert!(root.children()[0].body().is_empty());
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\n\nbody\n--b--\r"),
        Err(ParseError::MissingClosingDelimiter)
    );
}

#[test]
fn rejects_closing_boundary_before_any_opening_boundary() {
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b--\n"),
        Err(ParseError::InvalidMultipartDelimiter)
    );
}

#[test]
fn rejects_missing_close_and_keeps_boundary_prefixes_as_body_data() {
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\n\nbody\n--bX\n"),
        Err(ParseError::MissingClosingDelimiter)
    );
    let root =
        parse_mime(b"Content-Type: multipart/mixed; boundary=b\n\n--b\n\nbody\n--bX\n--b--\n")
            .expect("prefix lookalike is part of body");
    assert_eq!(root.children()[0].body(), b"body\n--bX");
}

#[test]
fn rejects_invalid_multipart_parameters_and_transfer_encoding() {
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=\"bad@\"\n\n--bad@--\n"),
        Err(ParseError::InvalidMultipartBoundary)
    );
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=b; BOUNDARY=c\n\n--b--\n"),
        Err(ParseError::DuplicateMultipartBoundary)
    );
    assert_eq!(
        parse_mime(b"Content-Type: multipart/mixed; boundary=b\nContent-Transfer-Encoding: base64\n\n--b--\n"),
        Err(ParseError::UnsupportedMultipartTransferEncoding)
    );
}

#[test]
fn enforces_multipart_part_count_and_depth_limits() {
    let mut many = b"Content-Type: multipart/mixed; boundary=b\n\n".to_vec();
    for _ in 0..MAX_MULTIPART_PARTS {
        many.extend_from_slice(b"--b\n\nleaf\n");
    }
    many.extend_from_slice(b"--b--\n");
    assert_eq!(parse_mime(&many), Err(ParseError::TooManyMultipartParts));

    let mut nested = Vec::new();
    for depth in 0..=MAX_MULTIPART_DEPTH {
        nested.extend_from_slice(
            format!("Content-Type: multipart/mixed; boundary=b{depth}\n\n--b{depth}\n").as_bytes(),
        );
    }
    nested.extend_from_slice(b"\nleaf\n");
    for depth in (0..=MAX_MULTIPART_DEPTH).rev() {
        nested.extend_from_slice(format!("--b{depth}--\n").as_bytes());
    }
    assert_eq!(
        parse_mime(&nested),
        Err(ParseError::MultipartNestingTooDeep)
    );
}

#[test]
fn enforces_aggregate_multipart_header_limit_before_parsing_all_parts() {
    let mut raw = b"Content-Type: multipart/mixed; boundary=b\n\n".to_vec();
    let mut field = Vec::new();
    for _ in 0..38 {
        field.extend_from_slice(b"X:");
        field.extend(std::iter::repeat_n(b'a', 900));
        field.push(b'\n');
    }
    field.extend_from_slice(b"\nbody\n");
    for _ in 0..2 {
        raw.extend_from_slice(b"--b\n");
        raw.extend_from_slice(&field);
    }
    raw.extend_from_slice(b"--b--\n");
    assert_eq!(parse_mime(&raw), Err(ParseError::MultipartHeadersTooLarge));
}

#[test]
fn rejects_noncanonical_base64_padding_and_line_wrapping() {
    for invalid in [
        &b"A==="[..],
        &b"Zh=="[..], // non-zero unused padding bits
        &b"Zm9="[..], // non-zero unused padding bits
        &b"Zm9vA==="[..],
    ] {
        assert_eq!(decode_base64(invalid), Err(DecodeError::InvalidBase64));
    }
    assert_eq!(decode_base64(b"Zg=="), Ok(b"f".to_vec()));
    assert_eq!(decode_base64(b"Zm8="), Ok(b"fo".to_vec()));
    assert_eq!(decode_base64(b"Zm9v"), Ok(b"foo".to_vec()));
    assert_eq!(decode_base64(b"Zm9v\r\nYmFy"), Ok(b"foobar".to_vec()));
    assert_eq!(decode_base64(b"Zm9v!"), Ok(b"foo".to_vec()));
}

#[test]
fn rejects_malformed_quoted_printable_escapes_and_lines() {
    for invalid in [&b"="[..], &b"=A"[..], &b"=XZ"[..], &b"bare\rreturn"[..]] {
        assert_eq!(
            decode_quoted_printable(invalid),
            Err(DecodeError::InvalidQuotedPrintable)
        );
    }
    assert_eq!(
        decode_quoted_printable(b"safe=20text\r\nnext=\r\nline"),
        Ok(b"safe text\r\nnextline".to_vec())
    );
    assert_eq!(
        decode_quoted_printable(b"line \t\r\nnext"),
        Ok(b"line\r\nnext".to_vec())
    );
    assert_eq!(
        decode_quoted_printable(b"first\r\nsecond"),
        Ok(b"first\r\nsecond".to_vec())
    );
    assert_eq!(decode_quoted_printable(b"=20\r\n"), Ok(b" \r\n".to_vec()));
    assert_eq!(decode_quoted_printable(b"=09\r\n"), Ok(b"\t\r\n".to_vec()));
    assert_eq!(decode_quoted_printable(b"A=20=\r\n"), Ok(b"A ".to_vec()));
    assert_eq!(
        decode_quoted_printable(b"hello =\r\nworld"),
        Ok(b"hello world".to_vec())
    );
    assert_eq!(
        decode_quoted_printable(b"first= \r\nsecond"),
        Err(DecodeError::InvalidQuotedPrintable)
    );
    assert_eq!(
        decode_quoted_printable(b"first=\t \r\nsecond"),
        Err(DecodeError::InvalidQuotedPrintable)
    );
}

#[test]
fn transfer_decoders_enforce_input_and_output_limits() {
    let too_large = vec![b'A'; MAX_TRANSFER_INPUT_BYTES + 1];
    assert_eq!(decode_base64(&too_large), Err(DecodeError::InputTooLarge));
    assert_eq!(
        decode_quoted_printable(&too_large),
        Err(DecodeError::InputTooLarge)
    );

    let encoded_len = MAX_DECODED_BODY_BYTES.div_ceil(3) * 4 + 4;
    let mut encoded = Vec::with_capacity(encoded_len + encoded_len / 76 * 2);
    for _ in 0..encoded_len / 76 {
        encoded.extend_from_slice(&[b'A'; 76]);
        encoded.extend_from_slice(b"\r\n");
    }
    encoded.extend(std::iter::repeat_n(b'A', encoded_len % 76));
    assert_eq!(decode_base64(&encoded), Err(DecodeError::OutputTooLarge));
    let mut expanded = Vec::with_capacity(MAX_DECODED_BODY_BYTES + MAX_DECODED_BODY_BYTES / 76 * 2);
    for _ in 0..(MAX_DECODED_BODY_BYTES + 1) / 76 {
        expanded.extend_from_slice(&[b'A'; 76]);
        expanded.extend_from_slice(b"\r\n");
    }
    expanded.extend(std::iter::repeat_n(b'A', (MAX_DECODED_BODY_BYTES + 1) % 76));
    assert_eq!(
        decode_quoted_printable(&expanded),
        Err(DecodeError::OutputTooLarge)
    );
}

#[test]
fn decodes_rfc2047_q_and_b_words_to_utf8() {
    assert_eq!(
        decode_unstructured_header_value(b" caf =?UTF-8?Q?=C3=A9?="),
        Ok(" caf é".to_owned())
    );
    assert_eq!(
        decode_unstructured_header_value(b"=?UTF-8?B?Y2Fmw6k=?="),
        Ok("café".to_owned())
    );
    assert_eq!(
        decode_unstructured_header_value(b"=?ISO-8859-1?B?Y2Fm6Q==?="),
        Ok("café".to_owned())
    );
    assert_eq!(
        decode_unstructured_header_value(b"=?UTF-8*en?Q?hello?="),
        Ok("hello".to_owned())
    );
}

#[test]
fn joins_adjacent_encoded_words_and_preserves_plain_ascii() {
    assert_eq!(
        decode_unstructured_header_value(b"subject: =?UTF-8?Q?first?= \t=?UTF-8?Q?_second?= tail"),
        Ok("subject: first second tail".to_owned())
    );
    assert_eq!(
        decode_unstructured_header_value(b"literal=?UTF-8?Q?word?= text"),
        Ok("literal=?UTF-8?Q?word?= text".to_owned())
    );
    for malformed in [
        &b"=?UTF-8?Q?bad=ZZ?="[..],
        &b"=?UTF-8?Q?x?=suffix"[..],
        &b"=?UTF-8?Q?unterminated"[..],
    ] {
        assert_eq!(
            decode_unstructured_header_value(malformed),
            Ok(String::from_utf8_lossy(malformed).into_owned())
        );
    }
    assert_eq!(
        decode_unstructured_header_value(b"=?UTF-8?Q?foo?= =?UTF-8?Q?bad=ZZ?="),
        Ok("foo =?UTF-8?Q?bad=ZZ?=".to_owned())
    );
    assert_eq!(
        decode_unstructured_header_value(b"=?X-UNKNOWN?Q?value?=suffix"),
        Ok("=?X-UNKNOWN?Q?value?=suffix".to_owned())
    );
    for invalid_language in [
        &b"=?UTF-8*bad!tag?Q?hello?="[..],
        &b"=?UTF-8*?Q?hello?="[..],
        &b"=?UTF-8*en*us?Q?hello?="[..],
        &b"=?UTF-8*en--US?Q?hello?="[..],
        &b"=?UTF-8*en-US1?Q?hello?="[..],
    ] {
        assert_eq!(
            decode_unstructured_header_value(invalid_language),
            Ok(String::from_utf8_lossy(invalid_language).into_owned())
        );
    }
}

#[test]
fn rejects_malformed_or_unsupported_encoded_words() {
    for (input, expected) in [
        (
            &b"=?UTF-8?X?value?="[..],
            DecodeError::UnsupportedEncodedWordEncoding,
        ),
        (
            &b"=?UTF-8?X-FOO?value?="[..],
            DecodeError::UnsupportedEncodedWordEncoding,
        ),
        (
            &b"=?X-UNKNOWN?Q?value?="[..],
            DecodeError::UnsupportedCharset,
        ),
        (&b"=?UTF-8?Q?=C3?="[..], DecodeError::InvalidCharsetData),
        (&b"=?UTF-8?Q?=1B?="[..], DecodeError::InvalidCharsetData),
        (
            &b"=?UTF-8?Q?=E2=80=AE?="[..],
            DecodeError::InvalidCharsetData,
        ),
    ] {
        assert_eq!(decode_unstructured_header_value(input), Err(expected));
    }
    assert_eq!(
        decode_unstructured_header_value(b"=?UTF/8?Q?value?="),
        Ok("=?UTF/8?Q?value?=".to_owned())
    );
    for malformed in [&b"=?UTF-8?B?Y2Fm*6k=?="[..], &b"=?UTF-8?Q?space here?="[..]] {
        assert_eq!(
            decode_unstructured_header_value(malformed),
            Ok(String::from_utf8_lossy(malformed).into_owned())
        );
    }
    assert_eq!(
        decode_unstructured_header_value(b"=?UTF-8?Q?=ZZ?="),
        Ok("=?UTF-8?Q?=ZZ?=".to_owned())
    );

    let max_word = format!("=?UTF-8?Q?{}?=", "a".repeat(63));
    assert_eq!(
        decode_unstructured_header_value(max_word.as_bytes()),
        Ok("a".repeat(63))
    );
    let word = format!("=?UTF-8?Q?{}?=", "a".repeat(64));
    assert_eq!(decode_unstructured_header_value(word.as_bytes()), Ok(word));
    assert_eq!(
        decode_unstructured_header_value(b"raw \xff header"),
        Err(DecodeError::InvalidHeaderText)
    );
}
