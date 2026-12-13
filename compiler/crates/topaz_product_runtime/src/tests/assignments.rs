use super::*;

#[test]
fn coalescing_array_assignment_rechecks_bounds_after_fallback_effects() {
    let mut assignment = operation("assignment", "coalesce");
    assignment.operands = vec![1, 2];
    let mut target = operation("expression/index", "");
    target.operands = vec![3, 4];
    let mut right = operation("expression/block", "");
    right.operands = vec![5, 6];
    let mut pop = operation("expression/call", "");
    pop.operands = vec![7];
    let mut machine = Machine::new(Arc::new(Program::new(
        Vec::new(),
        vec![
            assignment,
            target,
            right,
            operation("expression/identifier", "array"),
            operation("expression/integer", "0"),
            pop,
            operation("expression/identifier", "fallback"),
            operation("expression/identifier", "pop"),
        ],
    )));
    let array = Value::array(vec![Value::None]);
    let pop = topaz_value::bind_receiver_builtin(
        array.clone(),
        "pop",
        span(&operation("expression/member", "pop")),
    )
    .expect("admitted array method");
    let environment = EnvironmentFrame::root();
    environment.define("array".into(), RuntimeValue::Data(array));
    environment.define("pop".into(), RuntimeValue::Data(pop));
    environment.define(
        "fallback".into(),
        RuntimeValue::Data(Value::Some(Rc::new(Value::Int(7)))),
    );
    match machine.eval(0, environment) {
        Err(_) => {}
        Ok(_) => panic!("assignment into the removed array cell succeeded"),
    }
}
