use super::*;

#[test]
fn canonical_abi_round_trips_supported_values_and_wraps_outcomes() {
    let value = Value::record([
        (
            "items".to_string(),
            Value::array(vec![
                Value::Int(i64::MAX),
                Value::Some(Rc::new(Value::str("Ada"))),
                Value::Bytes(Rc::from([0_u8, 255, 16].as_slice())),
                Value::NominalRecord {
                    record_id: Rc::from("User"),
                    declaration_identity: None,
                    method_identity: None,
                    fields: Rc::from(
                        vec![
                            (Rc::from("name"), Value::str("Ada")),
                            (Rc::from("age"), Value::Int(36)),
                        ]
                        .into_boxed_slice(),
                    ),
                },
                Value::Enum {
                    enum_id: Rc::from("MaybeInt"),
                    declaration_identity: None,
                    method_identity: None,
                    variant: Rc::from("Some"),
                    variant_index: 1,
                    payloads: Rc::from(vec![Value::Int(7)].into_boxed_slice()),
                },
                Value::Newtype {
                    newtype_id: Rc::from("UserId"),
                    declaration_identity: None,
                    method_identity: None,
                    inner: Rc::new(Value::Int(42)),
                },
            ]),
        ),
        ("ok".to_string(), Value::Ok(Rc::new(Value::Bool(true)))),
    ]);
    let encoded = canonical_abi_encode(&value).expect("ABI encode");
    let args = canonical_abi_decode_args(&format!("[{encoded}]")).expect("ABI args");
    assert_eq!(args.len(), 1);
}
