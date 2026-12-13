use super::*;

#[test]
fn nominal_display_names_preserve_distinct_module_identities() {
    let facts = r#"{
      "schema":"topaz.self-target-adapter-facts/v1",
      "nominals":[
        {"name":"Token","identity":"left::Token","kind":"record","members":[{"name":"value","arity":1}]},
        {"name":"Token","identity":"right::Token","kind":"record","members":[{"name":"value","arity":1}]},
        {"name":"Message","identity":"left::Message","kind":"enum","members":[{"name":"Empty","arity":0},{"name":"Text","arity":1}]},
        {"name":"UserId","identity":"left::UserId","kind":"newtype","members":[]}
      ],
      "operationNominals":[{"operationId":"record-literal","identity":"left::Token","kind":"record"},{"operationId":"right-literal","identity":"right::Token","kind":"record"}]
    }"#;
    let mut record = operation("expression/record-literal", "");
    record.id = "record-literal".into();
    record.operands = vec![2];
    record.operand_labels = vec!["field-initializer[0]=value".into()];
    let mut right_record = record.clone();
    right_record.id = "right-literal".into();
    let program = Program::new(
        Vec::new(),
        vec![record, right_record, operation("expression/integer", "7")],
    );
    let mut machine =
        Machine::new_with_facts(Arc::new(program), Some(facts)).expect("nominal facts");
    let left =
        data(run_local(machine.eval_value(0, EnvironmentFrame::root())).expect("record literal"))
            .expect("record value");
    let call = operation("expression/call", "");
    let right =
        data(run_local(machine.eval_value(1, EnvironmentFrame::root())).expect("record literal"))
            .expect("record value");
    assert!(!topaz_value::value::values_equal(&left, &right).expect("record equality"));
    let Flow::Value(_) = machine
        .construct_enum(&call, "left::Message", "Text", vec![Value::str("🙂")])
        .expect("enum payload")
    else {
        panic!("enum result")
    };
    let Flow::Value(_) = machine
        .eval_nominal_member(&operation("expression/member", "Empty"), "left::Message")
        .expect("nullary variant")
    else {
        panic!("enum result")
    };
    let Flow::Value(_) = machine
        .construct_nominal(
            &call,
            "left::UserId",
            vec![RuntimeValue::Data(Value::Int(7))],
        )
        .expect("newtype")
    else {
        panic!("newtype result")
    };
}
