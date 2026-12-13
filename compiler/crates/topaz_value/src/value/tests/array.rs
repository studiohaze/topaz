use super::*;

#[test]
fn index_assignment_rejects_indices_that_cannot_fit_the_target() {
    let array = Value::array(vec![Value::Int(7)]);
    assert_eq!(index_slot(&array, &Value::Int(0), SP).unwrap().1, 0);
}

#[test]
fn optional_index_accessors_do_not_truncate_large_integers() {
    let receivers = [
        (Value::array(vec![Value::Int(7)]), "get"),
        (Value::Bytes(Rc::from([7_u8].as_slice())), "get"),
        (Value::Json(Rc::new(json_parse("[7]").unwrap())), "at"),
    ];
    for (receiver, method) in receivers {
        for index in [-1, 1, 1_i64 << 32, i64::MAX] {
            assert!(matches!(
                call_method(receiver.clone(), method, vec![Value::Int(index)], SP, SP).unwrap(),
                Value::None
            ));
        }
        assert!(matches!(
            call_method(receiver, method, vec![Value::Int(0)], SP, SP).unwrap(),
            Value::Some(_)
        ));
    }
}

#[test]
fn array_element_guards_observe_appends_and_alias_writes() {
    let value = Value::array(vec![Value::Int(1)]);
    let alias = value.clone();
    assert!(array_elements_match(&value, StableArrayElement::Int));
    let Value::Array(items) = &alias else {
        panic!("array");
    };
    items.push(Value::Int(2));
    assert!(array_elements_match(&value, StableArrayElement::Int));
    items.push(Value::str("bad"));
    assert!(!array_elements_match(&value, StableArrayElement::Int));
    items.borrow_mut()[2] = Value::Int(3);
    assert!(array_elements_match(&value, StableArrayElement::Int));
    items.borrow_mut()[0] = Value::Bool(false);
    assert!(!array_elements_match(&value, StableArrayElement::Int));
    *items.borrow_mut() = vec![Value::Bool(true)];
    assert!(array_elements_match(&value, StableArrayElement::Bool));
    assert!(!array_elements_match(&value, StableArrayElement::Int));
    items.borrow_mut().clear();
    assert!(array_elements_match(&value, StableArrayElement::Int));
    items.push(Value::Bool(true));
    assert!(!array_elements_match(&value, StableArrayElement::Int));
    assert!(array_elements_match(&value, StableArrayElement::Bool));
    assert!(!array_elements_match(
        &Value::Int(1),
        StableArrayElement::Int
    ));
}
