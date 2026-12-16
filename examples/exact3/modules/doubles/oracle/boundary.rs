// Additional adapter probes. The source test module supplies sample_schema.
#[test]
fn duplicate_and_protocol_boundaries() {
    assert_eq!(
        bounded_reorder_schedules(&[7], 1),
        vec![vec![7], vec![7, 7]]
    );
    let model = BTreeMap::from([("p".into(), ("v".into(), Binding::Double))]);
    let report = ProtocolCoverage::evaluate(&BTreeSet::from(["p".into()]), &model);
    assert!(report.coverage_complete);
    assert_eq!(
        report.receipt_lines(),
        vec!["verified assuming protocol p@v (double)"]
    );
}

#[test]
fn gap_and_callback_deadline() {
    struct Callback;
    impl L1Reducer for Callback {
        fn initial_state(&self) -> ReducerState {
            DemoReducer.initial_state()
        }
        fn step(
            &self,
            s: &ReducerState,
            i: &ReducerInput,
            _: &StepEnv,
        ) -> (ReducerState, Vec<ReducerEffect>) {
            let fx = match i {
                ReducerInput::Call { request_id, .. } => vec![ReducerEffect::InvokeCallback {
                    request_id: *request_id,
                    callback_name: "cb".into(),
                    args: Default::default(),
                }],
                _ => vec![],
            };
            (s.clone(), fx)
        }
    }
    let mut door = ModuleDoor::new(
        1,
        1,
        Target::Ios,
        vec![sample_schema()],
        SessionGrants::default(),
        false,
    )
    .unwrap();
    door.bind_package(
        "@exact/demo",
        "default",
        Binding::Double,
        BTreeSet::from(["core".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    let mut coords = HostCoordinatorRegistry::default();
    let mut h = L1SessionHost::new("@exact/demo", "default", Binding::Double, Callback);
    assert!(h.snapshot(&door).pending_requests.is_empty());
    h.apply_input(
        &mut door,
        &mut coords,
        ReducerInput::Gap {
            stream_name: "ticks".into(),
            dropped_count: 2,
            first_lost_seq: 3,
            last_lost_seq: 4,
        },
    )
    .unwrap();
    assert_eq!(h.pending_gaps["ticks"], 2);
    let (ctx, _) = h
        .call(
            &mut door,
            &mut coords,
            "inspect",
            Default::default(),
            1,
            CallOrigin::App,
            false,
            true,
            None,
        )
        .unwrap();
    assert_eq!(h.pending_callbacks[&ctx.request_id].deadline_ms, 50);
    h.pending_gaps.insert("ticks".into(), u64::MAX);
    let overflow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.apply_input(
            &mut door,
            &mut coords,
            ReducerInput::Gap {
                stream_name: "ticks".into(),
                dropped_count: 1,
                first_lost_seq: 5,
                last_lost_seq: 5,
            },
        )
        .unwrap();
    }));
    assert_eq!(overflow.is_err(), overflow_checked());
    assert_eq!(
        h.pending_gaps["ticks"],
        if overflow_checked() { u64::MAX } else { 0 }
    );
}

#[test]
fn preserve_float_min() {
    let v = f64::from_bits(15270209699236307230);
    assert_eq!(
        default_value_for_type(
            &sample_schema(),
            &TypeRef::Float {
                min: Some(v),
                max: None
            }
        )
        .as_f64()
        .unwrap()
        .to_bits(),
        v.to_bits()
    );
}

#[test]
fn schedule_bound_panics_at_usize_overflow() {
    let item = [0, 1, 2, 3];
    let panic = std::panic::catch_unwind(|| bounded_reorder_schedules(&item, usize::MAX));
    assert_eq!(panic.is_err(), overflow_checked());
}

#[test]
fn signed_zero_purity() {
    struct Zero(std::cell::Cell<bool>);
    impl L1Reducer for Zero {
        fn initial_state(&self) -> ReducerState {
            DemoReducer.initial_state()
        }
        fn step(
            &self,
            state: &ReducerState,
            _: &ReducerInput,
            _: &StepEnv,
        ) -> (ReducerState, Vec<ReducerEffect>) {
            let mut next = state.clone();
            let previous = self.0.replace(!self.0.get());
            next.session = serde_json::json!([if previous { -0.0 } else { 0.0 }]);
            (next, vec![])
        }
    }
    let env = StepEnv {
        now_ms: 10,
        target: Target::Ios,
        provider: "default".into(),
        grants: BTreeSet::new(),
        binding: Binding::Double,
    };
    let schedule = [(env, ReducerInput::Timer { wake_id: 1 })];
    assert!(verify_reducer_purity(&Zero(std::cell::Cell::new(false)), &schedule, 0).is_ok());
}

#[test]
fn ordered_loan_replacement() {
    let mut m = L0Interpreter::new(sample_schema());
    m.set_override("z", L0Outcome::Value(json!({"precise": u64::MAX})));
    m.set_override("a", L0Outcome::Timeout);
    m.set_override("b", L0Outcome::Cancel);
    assert!(matches!(m.evaluate_operation("b"), Ok(L0Outcome::Cancel)));
    m.set_override(
        "b",
        L0Outcome::Error {
            code: "λ".into(),
            message: "a\0b".into(),
        },
    );
    assert!(
        matches!(m.evaluate_operation("b"), Ok(L0Outcome::Error {code,message}) if code=="λ" && message=="a\0b")
    );
    assert!(matches!(m.evaluate_operation("a"), Ok(L0Outcome::Timeout)));
    assert!(matches!(m.evaluate_operation("z"), Ok(L0Outcome::Value(v)) if v["precise"]==u64::MAX));
    m.set_stream_series("z", vec![(u64::MAX, json!("last"))]);
    m.set_stream_series("a", vec![(3, json!(1))]);
    m.set_stream_series("a", vec![(4, json!(2))]);
    assert_eq!(
        m.drain_stream_samples("z", 0, u64::MAX),
        vec![json!("last")]
    );
    assert_eq!(m.drain_stream_samples("a", 3, 4), vec![json!(2)]);
}

#[test]
fn last_binding_capacity() {
    assert_eq!(crate::store::grow(1 << 30), 1 << 31);
    assert_eq!(crate::store::grow(1 << 31), u32::MAX as usize);
    assert_eq!(crate::store::grow(u32::MAX as usize - 1), u32::MAX as usize);
}

fn overflow_checked() -> bool {
    std::panic::catch_unwind(|| std::hint::black_box(usize::MAX) + 1).is_err()
}

#[test]
fn arithmetic_build_policy() {
    if let Ok(expect) = std::env::var("EXACT_EXPECT_CHECKS") {
        assert_eq!(overflow_checked(), expect == "on");
        assert_ne!(cfg!(debug_assertions), overflow_checked());
    }
}

#[test]
fn operation_diagnostic() {
    let schema = sample_schema();
    let name = "a\nλ";
    let expected = format!("unknown operation {name:?} in {}", schema.package_id);
    assert_eq!(
        L0Interpreter::new(schema)
            .evaluate_operation(name)
            .unwrap_err(),
        expected
    );
}
