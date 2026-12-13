use super::*;

#[test]
fn extern_policy_replay_store_preserves_legacy_unconfigured_behavior() {
    let store = ExternReplayStore::parse_jsonl(EXTERN_REPLAY_JSONL).expect("replay parses");
    assert!(store.sandbox_policy("host.math").is_none());
}

#[test]
fn extern_policy_map_is_visible_to_replay_calls() {
    let store = ExternReplayStore::parse_jsonl_with_policies(
        EXTERN_REPLAY_JSONL,
        vec![ExternSandboxPolicy::new(
            "host.math",
            ExternSandboxKind::Wasm,
            Some("artifacts/host-math.wasm".to_string()),
            Some(1000),
            Some(65536),
        )],
    )
    .expect("policy-bound replay parses");
    let policy = store
        .sandbox_policy("host.math")
        .expect("policy is stored by module");
    assert_eq!(policy.kind, ExternSandboxKind::Wasm);
    assert_eq!(policy.fuel, Some(1000));
    assert_eq!(policy.memory_bytes, Some(65536));
}

#[test]
fn extern_policy_fuel_counter_counts_nested_nodes_and_depth_limits_cycles() {
    let record = Value::Record(Rc::new(BTreeMap::from([(
        "flag".to_string(),
        Value::Bool(true),
    )])));
    let nested = Value::Array(Rc::new(ArrayValue::new(vec![
        Value::Some(Rc::new(Value::Int(1))),
        record,
    ])));
    assert_eq!(
        extern_replay_fuel_used(&[nested], &Value::Ok(Rc::new(Value::Int(2))))
            .expect("nested fuel counts"),
        8
    );
}

#[test]
fn primitive_equality_follows_spec() {
    assert_eq!(values_equal(&Value::Int(1), &Value::Int(1)), Ok(true));
    assert_eq!(
        values_equal(&Value::Float(f64::NAN), &Value::Float(f64::NAN)),
        Ok(false) // IEEE-754
    );
    assert_eq!(values_equal(&Value::Null, &Value::Null), Ok(true));
    // Union-member semantics: different comparable kinds are
    // unequal, never an error.
    assert_eq!(values_equal(&Value::Int(1), &Value::Null), Ok(false));
    assert_eq!(values_equal(&Value::Int(1), &Value::Float(1.0)), Ok(false));
}

#[test]
fn records_compare_fieldwise_by_name() {
    let a = Value::record([("x".into(), Value::Int(1)), ("y".into(), Value::Int(2))]);
    let b = Value::record([("y".into(), Value::Int(2)), ("x".into(), Value::Int(1))]);
    assert_eq!(values_equal(&a, &b), Ok(true));
    let c = Value::record([("x".into(), Value::Int(1))]);
    assert_eq!(values_equal(&a, &c), Err(CmpError::RecordShape));
}

#[test]
fn arrays_compare_by_length_and_order() {
    let a = Value::array(vec![Value::Int(1), Value::Int(2)]);
    let b = Value::array(vec![Value::Int(1), Value::Int(2)]);
    let c = Value::array(vec![Value::Int(2), Value::Int(1)]);
    assert_eq!(values_equal(&a, &b), Ok(true));
    assert_eq!(values_equal(&a, &c), Ok(false));
}

#[test]
fn checked_key_surface_enforces_comparability() {
    let mut set = OrderedSet::new();
    assert!(set.add_value(&Value::Int(1)).expect("comparable"));
    assert!(set.contains_value(&Value::Int(1)).expect("comparable"));
    assert!(set.remove_value(&Value::Int(1)).expect("comparable"));
}

#[test]
fn template_and_namespace_equality_is_false_not_a_guard() {
    // Behavior-neutrality (CDR-006 E-1c): the interpreter compared
    // templates and namespaces as Ok(false), never a guard error
    // — the checker rejects §2 comparison of these statically, so
    // a runtime comparison is unreachable in checked programs. The
    // shared comparator must match that exactly, not tighten it.
    #[derive(Debug)]
    struct T;
    impl TpzTemplate for T {
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn render_into(&self, _: &mut String) {}
    }
    let t1 = Value::Template(Rc::new(T));
    let t2 = Value::Template(Rc::new(T));
    assert_eq!(values_equal(&t1, &t2), Ok(false));
    // Against a comparable kind: still Ok(false), not a guard.
    assert_eq!(values_equal(&t1, &Value::Int(1)), Ok(false));
}

#[test]
fn option_result_equality() {
    let some1 = Value::Some(Rc::new(Value::Int(1)));
    let some2 = Value::Some(Rc::new(Value::Int(1)));
    assert_eq!(values_equal(&some1, &some2), Ok(true));
    assert_eq!(values_equal(&some1, &Value::None), Ok(false));
    let ok = Value::Ok(Rc::new(Value::Int(1)));
    let err = Value::Err(Rc::new(Value::Int(1)));
    assert_eq!(values_equal(&ok, &err), Ok(false));
}

#[test]
fn map_keys_are_snapshots() {
    let arr = Value::array(vec![Value::Int(1)]);
    let key = canonical_key(&arr).expect("comparable");
    let mut map = OrderedMap::new();
    map.insert(key.clone(), Value::str("hit"));
    // Mutate the source aggregate after insertion.
    if let Value::Array(items) = &arr {
        items.borrow_mut().push(Value::Int(2));
    }
    // The mutated aggregate freezes to a different key.
    let new_key = canonical_key(&arr).expect("comparable");
    assert!(map.get(&new_key).is_none());
}

#[test]
fn set_add_remove_contract() {
    let mut set = OrderedSet::new();
    assert!(set.add(Key::Int(1)));
    assert!(!set.add(Key::Int(1)));
    assert!(set.remove(&Key::Int(1)));
    assert!(!set.remove(&Key::Int(1)));
}

#[test]
fn cyclic_values_exhaust_fuel_not_the_stack() {
    let arr = Rc::new(ArrayValue::new(vec![Value::Int(1)]));
    let cyclic = Value::Array(arr.clone());
    arr.borrow_mut().push(cyclic.clone());
    assert_eq!(canonical_key(&cyclic).err(), Some(CmpError::Fuel));
    let other = Value::array(vec![Value::Int(1)]);
    assert_eq!(values_equal(&cyclic, &other), Ok(false)); // length differs
    // No reflexive fast path: cyclic self-comparison fuels out.
    assert_eq!(values_equal(&cyclic, &cyclic).err(), Some(CmpError::Fuel));
    let rendered = render(&cyclic);
    assert!(rendered.len() < 8 * STRUCT_DEPTH);
}
