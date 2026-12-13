use super::*;

#[test]
fn byte_buffer_static_calls_use_the_shared_value_contract() {
    let mut allocate = operation("expression/call", "ByteBuffer.allocate");
    allocate.call_method = "allocate".to_string();
    let mut from_bytes = operation("expression/call", "ByteBuffer.fromBytes");
    from_bytes.call_method = "fromBytes".to_string();
    let program = Program::new(Vec::new(), Vec::new());
    let mut machine = Machine::new(Arc::new(program));

    let Flow::Value(RuntimeValue::Data(_)) = run_local(machine.call_static(
        &allocate,
        "ByteBuffer",
        vec![Value::Int(3), Value::Int(17)],
    ))
    .expect("ByteBuffer.allocate") else {
        panic!("ByteBuffer.allocate did not return data");
    };

    let Flow::Value(RuntimeValue::Data(_)) = run_local(machine.call_static(
        &from_bytes,
        "ByteBuffer",
        vec![Value::Bytes(Rc::from([1_u8, 2, 3]))],
    ))
    .expect("ByteBuffer.fromBytes") else {
        panic!("ByteBuffer.fromBytes did not return data");
    };
}
