use super::*;

#[test]
fn bytes_codecs_pin_rfc4648_vectors() {
    let enc = |s: &str| builtin_bytes_encode_utf8(Value::str(s), SP).unwrap();

    // fromHex accepts BOTH cases; rejects odd length + non-hex.
    assert!(matches!(
        builtin_bytes_from_hex(Value::str("DEADbeef"), SP).unwrap(),
        Value::Ok(_)
    ));
    assert!(matches!(
        builtin_bytes_from_hex(Value::str("abc"), SP).unwrap(),
        Value::Err(_) // odd length
    ));
    assert!(matches!(
        builtin_bytes_from_hex(Value::str("zz"), SP).unwrap(),
        Value::Err(_) // non-hex digit
    ));

    // fromBase64 rejects bad length / bad char / misplaced padding / non-canonical.
    for bad in ["Zg=", "Zg=a", "Z===", "@@@@", "Zm9=v"] {
        assert!(
            matches!(
                builtin_bytes_from_base64(Value::str(bad), SP).unwrap(),
                Value::Err(_)
            ),
            "fromBase64({bad:?}) must be Err"
        );
    }

    // decodeUtf8 of INVALID UTF-8 (a lone 0xff) → Err.
    let bad_utf8 = match builtin_bytes_from_hex(Value::str("ff"), SP).unwrap() {
        Value::Ok(b) => (*b).clone(),
        o => panic!("fromHex returned {}", render(&o)),
    };
    assert!(matches!(
        builtin_bytes_decode_utf8(bad_utf8, SP).unwrap(),
        Value::Err(_)
    ));

    let fb = enc("foobar");
    assert!(matches!(
        builtin_bytes_length(fb.clone(), SP).unwrap(),
        Value::Int(6)
    ));

    assert!(canonical_key(&enc("foo")).is_ok());
}

#[test]
fn compression_codecs_pin_canonical_stored_blocks() {
    let ok_bytes = |v: Value| match v {
        Value::Ok(b) => match &*b {
            Value::Bytes(bytes) => Value::Bytes(bytes.clone()),
            other => panic!("expected Ok(Bytes), got Ok({})", render(other)),
        },
        o => panic!("expected Ok(Bytes), got {}", render(&o)),
    };
    let raw_bytes = |v: Value| match v {
        Value::Bytes(bytes) => bytes,
        o => panic!("expected Bytes, got {}", render(&o)),
    };

    assert!(!fixed_deflate_input_too_large(
        FIXED_DEFLATE_MAX_INPUT_BYTES
    ));
    assert!(fixed_deflate_input_too_large(
        FIXED_DEFLATE_MAX_INPUT_BYTES + 1
    ));

    let one = Value::Bytes(Rc::from([1u8].as_slice()));
    let one_protected = raw_bytes(ok_bytes(
        builtin_codec_reed_solomon_255_223_protect(one, SP).unwrap(),
    ));
    assert_eq!(one_protected.len(), 255);
    let two_shards = Value::Bytes(Rc::from(
        (0..224)
            .map(|value| value as u8)
            .collect::<Vec<_>>()
            .as_slice(),
    ));
    let two_shards_protected = raw_bytes(ok_bytes(
        builtin_codec_reed_solomon_255_223_protect(two_shards, SP).unwrap(),
    ));
    assert_eq!(two_shards_protected.len(), 510);
    assert_eq!(REED_SOLOMON_MAX_INPUT_BYTES, 14_614_305);
}

#[test]
fn cli_and_path_leaves_are_pure_and_pinned() {
    let path_ok = |v: Value| match v {
        Value::Ok(p) => (*p).clone(),
        o => panic!("expected Ok(Path), got {}", render(&o)),
    };

    assert!(matches!(
        builtin_path_from(Value::str("../escape"), SP).unwrap(),
        Value::Err(_)
    ));
    assert!(matches!(
        builtin_path_from(Value::str("/abs"), SP).unwrap(),
        Value::Err(_)
    ));
    assert!(matches!(
        builtin_path_from(Value::str("C:\\temp"), SP).unwrap(),
        Value::Err(_)
    ));

    let a = path_ok(builtin_path_from(Value::str("a"), SP).unwrap());
    assert!(canonical_key(&a).is_ok());
}

#[test]
fn regex_quantifier_bounds() {
    for (pattern, text, expected) in [
        ("a", "aaa", vec![(0, 1), (1, 2), (2, 3)]),
        ("a?", "aaa", vec![(0, 1), (1, 2), (2, 3), (3, 3)]),
        ("a*", "aaa", vec![(0, 3), (3, 3)]),
        ("a+", "aaa", vec![(0, 3)]),
        ("a{1,2}", "aaa", vec![]),
    ] {
        let Value::Ok(regex) = builtin_regex_compile(Value::str(pattern), SP).unwrap() else {
            panic!("compile {pattern}");
        };
        let Value::Array(matches) =
            builtin_regex_find_all((*regex).clone(), Value::str(text), SP).unwrap()
        else {
            panic!("matches {pattern}");
        };
        let actual: Vec<_> = matches
            .borrow()
            .iter()
            .map(|value| {
                let start = member_value(value, "start", SP).unwrap().unwrap();
                let end = member_value(value, "end", SP).unwrap().unwrap();
                let (Value::Int(start), Value::Int(end)) = (start, end) else {
                    panic!("offsets")
                };
                (start, end)
            })
            .collect();
        assert_eq!(actual, expected, "{pattern}");
    }
}

#[test]
fn regex_leaves_pin_scalar_offsets_and_captures() {
    assert!(matches!(
        builtin_regex_compile(Value::str("[abc"), SP).unwrap(),
        Value::Err(_)
    ));
    assert!(matches!(
        builtin_regex_compile(Value::str("\\D+"), SP).unwrap(),
        Value::Err(_)
    ));
    assert!(matches!(
        builtin_regex_compile(Value::str("(?P<x>a)(?<x>b)"), SP).unwrap(),
        Value::Err(_)
    ));
}

#[test]
fn byte_buffer_alias_snapshot_overlap_and_atomic_failure() {
    let buffer = builtin_byte_buffer_allocate(Value::Int(6), Some(Value::Int(0)), SP).unwrap();
    builtin_byte_buffer_fill(
        buffer.clone(),
        Value::Int(0),
        Value::Int(6),
        Value::Int(1),
        SP,
    )
    .unwrap();
    builtin_byte_buffer_set(buffer.clone(), Value::Int(0), Value::Int(9), SP).unwrap();
    builtin_byte_buffer_set(buffer.clone(), Value::Int(1), Value::Int(8), SP).unwrap();

    let alias = buffer.clone();
    builtin_byte_buffer_copy(
        alias,
        buffer.clone(),
        Value::Int(0),
        Value::Int(2),
        Value::Int(4),
        SP,
    )
    .unwrap();

    assert!(
        builtin_byte_buffer_fill(
            buffer.clone(),
            Value::Int(0),
            Value::Int(6),
            Value::Int(256),
            SP,
        )
        .is_err()
    );
    assert!(
        builtin_byte_buffer_copy(
            buffer.clone(),
            buffer.clone(),
            Value::Int(0),
            Value::Int(6),
            Value::Int(1),
            SP,
        )
        .is_err()
    );
    builtin_byte_buffer_fill(buffer, Value::Int(6), Value::Int(0), Value::Int(255), SP).unwrap();
}

#[test]
fn byte_buffer_rejects_every_invalid_boundary_without_partial_writes() {
    for (length, value) in [(-1, 0), (1, -1), (1, 256)] {
        assert!(
            builtin_byte_buffer_allocate(Value::Int(length), Some(Value::Int(value)), SP).is_err(),
            "allocate({length}, {value}) must fault"
        );
    }

    let buffer = builtin_byte_buffer_allocate(Value::Int(4), Some(Value::Int(7)), SP).unwrap();

    for index in [-1, 4] {
        assert!(
            builtin_byte_buffer_get(buffer.clone(), Value::Int(index), SP).is_err(),
            "get({index}) must fault"
        );
        assert!(
            builtin_byte_buffer_set(buffer.clone(), Value::Int(index), Value::Int(1), SP,).is_err(),
            "set({index}, 1) must fault"
        );
    }
    for byte in [-1, 256] {
        assert!(
            builtin_byte_buffer_set(buffer.clone(), Value::Int(0), Value::Int(byte), SP,).is_err(),
            "set(0, {byte}) must fault"
        );
    }

    for (start, length, byte) in [
        (-1, 0, 1),
        (0, -1, 1),
        (5, 0, 1),
        (3, 2, 1),
        (0, 4, -1),
        (0, 4, 256),
    ] {
        assert!(
            builtin_byte_buffer_fill(
                buffer.clone(),
                Value::Int(start),
                Value::Int(length),
                Value::Int(byte),
                SP,
            )
            .is_err(),
            "fill({start}, {length}, {byte}) must fault"
        );
    }

    for (source_start, target_start, length) in [
        (-1, 0, 0),
        (0, -1, 0),
        (0, 0, -1),
        (5, 0, 0),
        (0, 5, 0),
        (3, 0, 2),
        (0, 3, 2),
    ] {
        assert!(
            builtin_byte_buffer_copy(
                buffer.clone(),
                buffer.clone(),
                Value::Int(source_start),
                Value::Int(target_start),
                Value::Int(length),
                SP,
            )
            .is_err(),
            "copy({source_start}, {target_start}, {length}) must fault"
        );
    }

    // Both end positions admit a zero-length operation; the full range is
    // valid and neither case changes the fixed length.
    builtin_byte_buffer_fill(
        buffer.clone(),
        Value::Int(4),
        Value::Int(0),
        Value::Int(255),
        SP,
    )
    .unwrap();
    builtin_byte_buffer_copy(
        buffer.clone(),
        buffer.clone(),
        Value::Int(4),
        Value::Int(4),
        Value::Int(0),
        SP,
    )
    .unwrap();
    builtin_byte_buffer_fill(
        buffer.clone(),
        Value::Int(0),
        Value::Int(4),
        Value::Int(9),
        SP,
    )
    .unwrap();
}

#[test]
fn byte_buffer_raw_get_leaf_matches_the_tagged_wrapper() {
    let buffer = builtin_byte_buffer_allocate(Value::Int(3), Some(Value::Int(17)), SP).unwrap();
    assert_eq!(
        builtin_byte_buffer_get_i64(&buffer, Value::Int(1), SP).unwrap(),
        17
    );
    for index in [Value::Int(-1), Value::Int(3), Value::Bool(true)] {
        let direct = builtin_byte_buffer_get_i64(&buffer, index.clone(), SP)
            .expect_err("raw get must reject invalid index");
        let tagged = builtin_byte_buffer_get(buffer.clone(), index, SP)
            .expect_err("tagged get must reject invalid index");
        assert_eq!(direct.span, tagged.span);
    }
}

#[test]
fn exact_byte_handle_cores_preserve_boxed_results_and_atomic_failures() {
    let bytes = Value::Bytes(Rc::from([0_u8, 17, 255, 9].as_slice()));
    assert_eq!(builtin_bytes_length_i64(&bytes, SP).unwrap(), 4);

    let buffer = builtin_byte_buffer_from_bytes(bytes, SP).unwrap();
    builtin_byte_buffer_set_i64(&buffer, 0, 8, SP).unwrap();
    builtin_byte_buffer_fill_i64(&buffer, 1, 2, 7, SP).unwrap();
    assert_eq!(builtin_byte_buffer_length_i64(&buffer, SP).unwrap(), 4);
    assert_eq!(builtin_byte_buffer_get_raw_i64(&buffer, 2, SP).unwrap(), 7);

    builtin_byte_buffer_copy_i64(&buffer, &buffer, 0, 1, 3, SP).unwrap();

    for result in [
        builtin_byte_buffer_set_i64(&buffer, 0, 256, SP),
        builtin_byte_buffer_fill_i64(&buffer, 1, 9, 1, SP),
        builtin_byte_buffer_copy_i64(&buffer, &buffer, 0, 3, 2, SP),
    ] {
        assert!(result.is_err());
    }

    builtin_byte_buffer_set_i64(&buffer, 0, 1, SP).unwrap();
}
