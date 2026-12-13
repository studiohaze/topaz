use super::*;

#[test]
fn host_requirement_uses_the_resolved_builtin_identity() {
    let mut call = operation("expression/call", "");
    call.call_method = "readText".to_string();
    call.call_target = "user.reader::readText".to_string();
    assert!(!operation_requires_host(&call));

    call.call_target = "builtin::FS".to_string();
    assert!(operation_requires_host(&call));

    call.call_method.clear();
    call.call_target = "builtin::__lispexEvaluate".to_string();
    assert!(operation_requires_host(&call));
}

#[test]
fn target_facts_preserve_nominal_declaration_order() {
    let facts = r#"{
        "schema":"topaz.self-target-adapter-facts/v1",
        "nominals":[
            {"name":"Model","identity":"src.model::Model","kind":"record","members":[
                {"name":"source","arity":1},{"name":"status","arity":1}
            ]},
            {"name":"Msg","identity":"src.model::Msg","kind":"enum","members":[
                {"name":"Changed","arity":1},{"name":"Reset","arity":0}
            ]}
        ],
        "operationNominals":[]
    }"#;
    let program = Program::new(Vec::new(), Vec::new());
    let machine = Machine::new_with_facts(Arc::new(program), Some(facts)).expect("target facts");
    let member = operation("expression/member", "Reset");
    let Flow::Value(RuntimeValue::Data(Value::Enum {
        variant_index,
        payloads,
        ..
    })) = machine
        .eval_nominal_member(&member, "src.model::Msg")
        .expect("zero-payload variant")
    else {
        panic!("enum member did not construct a value");
    };
    assert_eq!(variant_index, 1);
    assert!(payloads.is_empty());

    let Flow::Value(RuntimeValue::Data(Value::NominalRecord { .. })) = machine
        .construct_nominal(
            &operation("expression/call", ""),
            "Model",
            vec![
                RuntimeValue::Data(Value::str("text")),
                RuntimeValue::Data(Value::Int(2)),
            ],
        )
        .expect("nominal record")
    else {
        panic!("record constructor was not nominal");
    };
}

#[test]
fn private_typed_json_null_decodes_as_none() {
    assert!(matches!(
        json_to_value(&JsonValue::Null).expect("JSON null"),
        Value::None
    ));
}

fn compact_module_image(version: u8, flags: u8) -> Vec<u8> {
    let mut bytes = b"TPZIMAGE".to_vec();
    bytes.push(version);
    if version == 2 {
        compact_u32(&mut bytes, topaz_value::LITERAL_TABLE_MARKER);
        compact_string(&mut bytes, topaz_value::LITERAL_TABLE_ENCODING);
    }
    compact_u32(&mut bytes, 0);
    compact_u32(&mut bytes, 1);
    compact_string(&mut bytes, "std.json");
    bytes.push(flags);
    compact_u32(&mut bytes, 0);
    if version == 2 {
        compact_u32(&mut bytes, 17);
        compact_string(&mut bytes, "topaz-5.21");
    }
    bytes
}

#[test]
fn compact_module_flags_preserve_entry_and_generated_std() {
    for version in [1, 2] {
        for (flags, entry, generated_std) in [
            (0, false, false),
            (1, true, false),
            (2, false, true),
            (3, true, true),
        ] {
            let program =
                parse_embedded_program(&compact_module_image(version, flags), b"TPZIMAGE", "test")
                    .expect("valid module flags");
            assert_eq!(program.modules.len(), 1);
            let module = &program.modules[0];
            assert_eq!(module.entry, entry, "flags {flags}");
            assert_eq!(module.generated_std, generated_std, "flags {flags}");
            assert_eq!(module.source_ordinal, if version == 2 { 17 } else { 0 });
        }
    }
}

#[test]
fn json_to_value_owned_keeps_every_element_across_release_batches() {
    // The consuming walk releases array elements in batches, so a document
    // longer than two batches crosses every kind of batch boundary.
    let count = 2 * crate::runtime::model::JSON_RELEASE_BATCH + 3;
    let input = format!(
        "[{}]",
        (0..count)
            .map(|index| format!(r#"{{"i":{index},"s":"v{index}","n":[{index},null]}}"#))
            .collect::<Vec<_>>()
            .join(",")
    );
    let owned = json_to_value_owned(topaz_value::value::json_parse(&input).expect("parses"))
        .expect("decodes");
    let Value::Array(items) = &owned else {
        panic!("expected an array");
    };
    let items = items.borrow();
    assert_eq!(items.len(), count);
    for (index, item) in items.iter().enumerate() {
        let Value::Record(fields) = item else {
            panic!("element {index} is not a record");
        };
        assert!(
            matches!(fields.get("i"), Some(Value::Int(value)) if *value == index as i64),
            "element {index} field i"
        );
    }
}

#[test]
fn static_assertion_without_print_keeps_the_supplied_host() {
    let mut call = operation("expression/call", "");
    call.call_target = "builtin::Test".to_string();
    call.call_method = "assertEq".to_string();
    assert!(operation_requires_host(&call));
}
