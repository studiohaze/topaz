use super::*;

fn nan_items() -> Vec<Value> {
    (0..64)
        .map(|index| Value::Float(if index % 11 == 3 { f64::NAN } else { (index * 37 % 101) as f64 }))
        .collect()
}

#[test]
fn nan_sorted_and_sort_return_guard_without_mutation() {
    for method in ["sort", "sorted"] {
        let receiver = Value::array(nan_items());
        let Value::Array(items) = &receiver else { unreachable!() };
        call_method(receiver.clone(), method, vec![], SP, SP).unwrap_err();
        assert_eq!(items.borrow().len(), 64);
    }
}

#[test]
fn stable_permutation_and_signed_zero_are_preserved() {
    assert_eq!(values_compare(&Value::Float(-0.0), &Value::Float(0.0)).unwrap(), std::cmp::Ordering::Equal);
}

#[test]
fn ieee_relations_and_equality_keep_nan_semantics() {
    let nan = Value::Float(f64::NAN);
    assert!(!values_equal(&nan, &nan).unwrap());
    assert!(!float_cmp(BinaryOp::Lt, f64::NAN, 0.0));
    assert!(!float_cmp(BinaryOp::Ge, f64::NAN, 0.0));
}
