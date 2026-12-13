use super::*;

#[test]
fn json_utf8_cursor_preserves_numbers_and_error_columns() {
    for (input, position) in [
        ("[\"한글😀\",1e2,]", (1, 12)),
        ("[\"한글😀\",\n1e2,]", (2, 5)),
    ] {
        let error = json_parse(input).unwrap_err();
        assert_eq!((error.line, error.column), position, "{input}");
    }
}

#[test]
fn json_exact_int_handles_i128_exponent_boundaries_without_overflow() {
    fn number_int(text: &str) -> Option<i64> {
        match json_parse(text).expect("valid JSON number") {
            JsonValue::Number(number) => number.int,
            other => panic!("expected number, got {other:?}"),
        }
    }

    let i128_max = "170141183460469231731687303715884105727";
    assert_eq!(number_int(&format!("1e{i128_max}")), None);
    assert_eq!(number_int(&format!("0e{i128_max}")), Some(0));
    assert_eq!(
        number_int("0e9999999999999999999999999999999999999999"),
        None
    );
}
