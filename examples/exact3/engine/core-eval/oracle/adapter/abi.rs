use exact_core_eval::{self as ce, Scope, Step, Trap};
use exact_plan::{builder::PlanBuilder, Plan, SlotsId, TypeKind, Value};

// R12: the reference's `n + 1`, `pc as u32 + 1` and `MAX - used` panic
// when the build checks integer overflow, a setting independent of
// debug_assertions. oracle/adapter/settings.sh runs this file with the two
// set independently on both sides.
fn overflow_checks() -> bool {
    let x = std::hint::black_box(u8::MAX);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let panicked = std::panic::catch_unwind(|| std::hint::black_box(x + 1)).is_err();
    std::panic::set_hook(hook);
    panicked
}

struct Host(Value);
impl Scope for Host {
    fn slot(&mut self, _: SlotsId, _: usize) -> Result<Value, Trap> {
        Ok(self.0.clone())
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        Some(0)
    }
}

#[test]
fn unchanged_handles() {
    let sibling = Value::list(vec![Value::Unit]);
    let v = Value::record(vec![
        sibling.clone(),
        Value::Number(f64::from_bits(0xfff8000000000300)),
    ]);
    let Value::Record(xs) = ce::one_nan(v) else {
        panic!()
    };
    assert!(ce::same(&sibling, &xs[0]));
    assert_eq!(xs[1].as_number().unwrap().to_bits(), ce::ONE_NAN);
}

#[test]
fn markers_and_projected_steps() {
    let mut host = Host(Value::list(vec![Value::Number(27.)]));
    let wire = [3, 37, 38, 0, 0, 40];
    let p = Plan::default();
    let result = ce::run_marked(
        &ce::lower(&wire).unwrap(),
        &wire,
        &p,
        &mut host,
        &[0, 2],
        |i, _, locals, bind| {
            assert_eq!(bind, i == 0);
            assert_eq!(locals.len(), i);
            Ok(bind.then_some(Value::Bool(true)))
        },
    )
    .unwrap();
    assert_eq!(result, Value::Bool(true));
    let mut steps = ce::lower(&[6, 0, 0, 0, 0, 33, 2, 40]).unwrap();
    steps[0].projected_length(SlotsId(0), 0);
    assert_eq!(ce::run(&steps, &p, &mut host).unwrap(), Value::Number(27.));
}

#[test]
fn capture_and_type_errors() {
    let mut builder = PlanBuilder::new(0, 1);
    let ty = builder.primitive(TypeKind::Number);
    let p = builder.finish().unwrap();
    let n = Value::Number(f64::INFINITY);
    assert!(ce::check_value(&p, ty, &n, true).is_ok());
    assert!(matches!(
        ce::check_value(&p, ty, &n, false),
        Err(ce::ValueError::NonFinite)
    ));
    assert!(matches!(
        ce::check_value(&p, ty, &Value::Unit, true),
        Err(ce::ValueError::Type)
    ));
}

struct Runtime {
    routes: ce::routes::Routes,
    refused: Vec<String>,
    resets: u32,
}
impl Scope for Runtime {
    fn slot(&mut self, _: SlotsId, pc: usize) -> Result<Value, Trap> {
        Err(Trap::Malformed { pc })
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        Some(0)
    }
    fn routes(&self) -> Option<&ce::routes::Routes> {
        Some(&self.routes)
    }
    fn refuse(&mut self, intent: &str, message: &str) {
        self.refused.push(format!("{intent} {message}"));
    }
    fn note_route_reset(&mut self) {
        self.resets += 1;
    }
    fn clock(&mut self) -> Option<f64> {
        Some(51.25)
    }
    fn geometry(
        &mut self,
        op: exact_plan::Stdlib,
        args: &[Value],
        pc: usize,
    ) -> Result<Value, Trap> {
        assert_eq!(args, &[Value::Unit]);
        assert_eq!(pc, 1);
        Ok(Value::Number(op as u32 as f64))
    }
}

#[test]
fn scope_calls_and_redirects() {
    let plan = contract::compile(
        r#"routes nav
  home "/"
    item "/item/:id: uint"
  redirect "/old/:id: uint" -> item status = 301
component Home
  state name = "abc"
  view
    text name
"#,
    )
    .unwrap();
    // The scope may have a different plan than the executing frame.
    let p = Plan::default();
    let (routes, router) = ce::routes::Routes::from_launch(&plan, "/").unwrap();
    let mut host = Runtime {
        routes,
        refused: vec![],
        resets: 0,
    };
    let run = |host: &mut Runtime, r: &Value, id: u8, url: &str| {
        let steps = ce::lower(&[38, 0, 0, 38, 1, 0, 33, id, 40]).unwrap();
        ce::run_with_locals(&steps, &p, host, &[r.clone(), Value::str(url)]).unwrap()
    };
    for id in [8, 9, 13, 14] {
        let redirected = run(&mut host, &router, id, "/old/42#here");
        let direct = run(&mut host, &router, id, "/item/42#here");
        assert_ne!(router, direct);
        assert_eq!(redirected, direct, "verb {id}");
    }
    assert_eq!(host.resets, 2);
    assert!(host.refused.is_empty());
    let invalid = run(&mut host, &router, 9, "/old/not-a-number");
    assert_eq!(invalid, router);
    assert_eq!(host.refused, ["push no route matches /old/not-a-number"]);
    let (routes, rooted) = ce::routes::Routes::from_launch_rooted(&plan, "/item/42").unwrap();
    host.routes = routes;
    let top = ce::lower(&[38, 0, 0, 33, 17, 40]).unwrap();
    assert_eq!(
        ce::run_with_locals(&top, &p, &mut host, &[rooted]).unwrap(),
        Value::Number(1.)
    );
    for id in [31, 32] {
        let mut steps = ce::lower(&[4, 33, id, 40]).unwrap();
        for operand in [1, 1u64 << 32, u64::MAX] {
            steps[1].operand = operand;
            assert_eq!(
                ce::run(&steps, &p, &mut host).unwrap(),
                Value::Number(id as f64)
            );
        }
    }
    assert_eq!(
        ce::run(&ce::lower(&[33, 0, 40]).unwrap(), &p, &mut host).unwrap(),
        Value::Number(51.25)
    );
    assert!(matches!(
        ce::run(
            &ce::lower(&[33, 0, 40]).unwrap(),
            &p,
            &mut Host(Value::Unit)
        ),
        Err(Trap::TypeMismatch { pc: 0, .. })
    ));
}

#[test]
fn delegate_on_live_frame() {
    fn custom(f: &mut ce::Frame<'_>, s: &Step) -> Result<(), Trap> {
        let mut delegated = s.clone();
        delegated.operand = 0;
        ce::op::load_slot(f, &delegated)?;
        ce::calls::length(f, &delegated)?;
        delegated.operand = 2f64.to_bits();
        ce::op::number(f, &delegated)?;
        ce::op::add(f, s)?;
        ce::op::finish(f, s)
    }
    let p = contract::compile("component Home\n  state name = \"abc\"\n  view\n    text name\n")
        .unwrap();
    let mut host = Host(Value::str("hello"));
    assert_eq!(
        ce::run(
            &[Step {
                run: custom,
                pc: 7,
                operand: 1
            }],
            &p,
            &mut host
        )
        .unwrap(),
        Value::Number(7.)
    );
}

#[test]
fn grow_after_host_effect() {
    let mut wire = vec![38, 0, 0];
    wire.extend(std::iter::repeat_n(4, 600));
    wire.extend(std::iter::repeat_n(36, 600));
    wire.extend([33, 2, 40]);
    let large = Value::str(&"a".repeat(32768));
    let p = Plan::default();
    let mut count = 0;
    let mut host = Host(Value::Unit);
    let mut marked = vec![3, 37];
    marked.extend(wire);
    let result = ce::run_marked(
        &ce::lower(&marked).unwrap(),
        &marked,
        &p,
        &mut host,
        &[0],
        |_, _, _, bind| {
            assert!(bind);
            count += 1;
            Ok(Some(large.clone()))
        },
    )
    .unwrap();
    assert_eq!(count, 1);
    assert_eq!(result, Value::Number(32768.));
}

#[test]
fn nested_traps() {
    use ce::{QuestionSite as Q, ReadSite as R};
    let p = contract::compile(
        "component Home:\n  state n = 1\n  derive d = n\n  view:\n    text \"x\"\n",
    )
    .unwrap();
    let derive = R::Derive(exact_plan::DerivesId(0));
    for leaf in [
        Trap::Constraint("key. reason\n\"\u{1}"),
        Trap::SlotValue {
            slot: 0,
            typed: false,
        },
        Trap::NonFiniteSourceArgument {
            pc: Some(7),
            argument: 0,
        },
        Trap::NonFiniteSourceArgument {
            pc: Some(u32::MAX as usize),
            argument: 0,
        },
        Trap::NonFiniteSourceArgument {
            pc: None,
            argument: 11,
        },
        Trap::MissingCapability {
            pc: 3,
            capability: "geometry",
        },
        Trap::ValueTooDeep { pc: 2 },
    ] {
        let wrapped = leaf
            .clone()
            .asking(Q::List)
            .at(R::Region(6))
            .asking(Q::Argument(4))
            .asking(Q::Gate);
        let expected = format!("Trap({wrapped:?}) in derive {:?}", p.str(p.derives[0].name));
        let outer = wrapped.at(derive);
        assert_eq!(outer.request_message(&p), expected);
        assert_eq!(
            outer.message(&p),
            format!(
                "derive `d` refused because region 6 refused because {}",
                leaf.message(&p)
            )
        );
        assert_eq!(outer.constraint(), leaf.constraint());
        assert!(!outer.refused());
        assert_eq!(outer.clone().at(R::Region(42)), outer);
    }
    assert_eq!(
        Trap::Constraint("key. reason").asking(Q::Key).constraint(),
        Some("key")
    );
    let slot = Trap::SlotValue {
        slot: 0,
        typed: true,
    };
    assert_eq!(slot.clone().at(derive), slot);
}

#[test]
fn copied_children_retain_distinct_handles() {
    let a = Value::record(vec![Value::Unit]);
    let b = Value::record(vec![Value::Unit]);
    assert!(!ce::same(&a, &b));
    let p = Plan::default();
    let mut host = Host(Value::Unit);
    let steps = ce::lower(&[38, 1, 0, 38, 0, 0, 38, 1, 0, 14, 3, 0, 0, 0, 40]).unwrap();
    let Value::List(v) =
        ce::run_with_locals(&steps, &p, &mut host, &[a.clone(), b.clone()]).unwrap()
    else {
        panic!()
    };
    assert!(ce::same(&v[0], &b) && ce::same(&v[1], &a) && ce::same(&v[2], &b));
    let ys = ce::lists::sort_by(
        &v,
        &[Value::Number(2.), Value::Number(1.), Value::Number(2.)],
        false,
    )
    .unwrap();
    assert!(ce::same(&ys[0], &a) && ce::same(&ys[1], &b));
    let first = ce::lower(&[38, 0, 0, 33, 24, 32, 40]).unwrap();
    assert!(ce::same(
        &ce::run_with_locals(&first, &p, &mut host, &[Value::List(v)]).unwrap(),
        &b
    ));
}

#[test]
fn dynamic_selection_and_boundaries() {
    use ce::{Demand::*, ValueSize};
    use exact_plan::{bytes::Reader, Opcode, Stdlib};
    for op in Opcode::ALL {
        assert_eq!(ce::supports(&format!("{op:?}")), ce::supported_opcode(op));
        assert_eq!(
            ce::handler(op).is_some(),
            ce::supported_opcode(op) && !matches!(op, Opcode::Call)
        );
    }
    assert!(!ce::supports("number"));
    assert!(ce::calls::supports(Stdlib::Frame));
    assert!(ce::calls::handler(Stdlib::Frame).is_some());
    let (op, args) = ce::instruction(&mut Reader::new(&[6, 1, 0, 0, 0])).unwrap();
    assert!(matches!(op, Opcode::LoadSlot));
    assert_eq!(args, [1, 0, 0]);
    for bytes in [&[6, 1, 0, 0][..], &[255][..], &[]] {
        assert!(matches!(
            ce::instruction(&mut Reader::new(bytes)),
            Err(Trap::Malformed { pc: 0 })
        ));
    }
    assert_eq!(More.merge(Retry), MoreOrRetry);
    assert_eq!(Observe.merge(More), More);
    assert_eq!(Refresh.merge(Retry), Refresh);
    assert_eq!(Retry.merge(Retry), Retry);
    let mut acc = ValueSize::container();
    assert_eq!(acc.remaining(), (16_777_215, 67_108_864));
    for _ in 0..23 {
        acc.add(acc, 5).unwrap()
    }
    acc.add(acc, 5).unwrap();
    assert_eq!(acc.remaining().0, 0);
    assert!(matches!(
        acc.add(ValueSize::container(), 7),
        Err(Trap::ValueTooLarge { pc: 7 })
    ));
    assert_eq!(ce::held_bits(f64::NAN), ce::ONE_NAN);
    assert_eq!(ce::equal(&Value::Unit, &Value::Unit), Some(true));
    assert!(!ce::equivalent(&Value::Number(0.), &Value::Number(-0.)));
    assert!(ce::format::format_day(&[]).is_none());
    assert!(ce::format::format_date(&[]).is_none());
    assert!(ce::format::format_number(&[]).is_none());
    assert_eq!(
        ce::run_at_depth(
            &ce::lower(&[4, 40]).unwrap(),
            &Plan::default(),
            &mut Host(Value::Unit),
            1
        )
        .unwrap(),
        Value::Unit
    );
}

#[test]
fn failure_order_and_bad_indices() {
    let p = Plan::default();
    for t in [
        Trap::SlotValue {
            slot: 0,
            typed: false,
        },
        Trap::NoResult.at(ce::ReadSite::Derive(exact_plan::DerivesId(0))),
        Trap::NoResult.at(ce::ReadSite::Resource(0)),
    ] {
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t.message(&p))).is_err());
    }
    let mut shallow = ce::ValueSize::container();
    for _ in 0..24 {
        shallow.add(shallow, 0).unwrap();
    }
    let mut deep = ce::ValueSize::container();
    for _ in 0..64 {
        let mut parent = ce::ValueSize::container();
        parent.add(deep, 0).unwrap();
        deep = parent;
    }
    assert!(matches!(
        shallow.add(deep, 42),
        Err(Trap::ValueTooDeep { pc: 42 })
    ));
    if overflow_checks() {
        assert!(std::panic::catch_unwind(|| shallow.remaining()).is_err());
    }
    let mut host = Host(Value::Unit);
    let bytes = [3, 37, 40];
    assert!(matches!(
        ce::run_marked(
            &ce::lower(&bytes).unwrap(),
            &bytes,
            &p,
            &mut host,
            &[0],
            |_, _, _, _| Ok(None)
        ),
        Err(Trap::Malformed { pc: 0 })
    ));
}

#[test]
fn wide_marker_index_and_reordered_steps() {
    let wire = [3, 40];
    let mut steps = ce::lower(&wire).unwrap();
    let p = Plan::default();
    let mut scope = Host(Value::Unit);
    for (pc, markers, expected) in [
        (32768, (0..=32768).collect::<Vec<u32>>(), [32768, 1]),
        (2, vec![1, 1, 2], [2, 1]),
        (0, vec![0, 0, 1], [1, 2]),
    ] {
        steps[0].pc = pc;
        let mut visits = Vec::new();
        ce::run_marked(&steps, &wire, &p, &mut scope, &markers, |i, _, _, binds| {
            assert!(!binds);
            visits.push(i);
            Ok(None)
        })
        .unwrap();
        assert_eq!(visits, expected);
    }
}

fn audit_call(id: u8, x: Value) -> Value {
    let ops = ce::lower(&[38, 0, 0, 33, id, 40]).unwrap();
    ce::run_with_locals(&ops, &Plan::default(), &mut Host(Value::Unit), &[x]).unwrap()
}

#[test]
fn audit_large_angles() {
    let mut results = vec![];
    let mut expected = vec![];
    for (id, x, want) in [
        (52, 0x444b1ae4d6e2ef51, 0xbfe8b7405ea93d2au64),
        (52, 0xd1b0f287ca1d5254, 0xbfe7b9279b932721),
        (53, 0x4735732e8c3a1f79, 0x3fe0244cb78b1341),
    ] {
        results.push(
            audit_call(id, Value::Number(f64::from_bits(x)))
                .as_number()
                .unwrap()
                .to_bits(),
        );
        expected.push(want);
    }
    assert_eq!(results, expected);
}

#[test]
fn audit_case() {
    let lower = audit_call(38, Value::str("\u{a7dd}\u{1df40}"));
    let upper = audit_call(56, Value::str("\u{277}\u{1df41}"));
    assert_eq!(
        (lower.as_str(), upper.as_str()),
        (Some("\u{277}\u{1df41}"), Some("\u{a7dd}\u{1df40}"))
    );
}

#[test]
fn audit_debug() {
    let p = contract::compile(
        "component Home:\n  state n = 1\n  derive d0 = n\n  view:\n    text \"x\"\n",
    )
    .unwrap();
    let s="\u{300}a\u{300}\u{378}\u{200b}\u{200e}\u{2028}\u{2029}\u{feff}\u{e000}\u{fdd0}\u{10ffff}\u{e0001}";
    let t = Trap::Constraint(s).at(ce::ReadSite::Derive(exact_plan::DerivesId(0)));
    assert_eq!(
        t.request_message(&p),
        format!("Trap(Constraint({s:?})) in derive \"d0\"")
    );
}

#[test]
fn audit_pc() {
    let p = Plan::default();
    for pc in [None, Some(u32::MAX as usize), Some(usize::MAX)] {
        let t = Trap::NonFiniteSourceArgument { pc, argument: 0 };
        let mut expected = "source argument 1 contains a non-finite number".to_owned();
        if let Some(pos) = pc {
            expected.push_str(&format!(" at byte {pos}"));
        }
        assert_eq!(t.message(&p), expected);
        assert_eq!(t.request_message(&p), expected);
    }
}

#[test]
fn audit_instruction() {
    for wire in [
        &[0, 0][..],
        &[0, 1, 2, 3],
        &[6, 1, 2],
        &[9, 1],
        &[35, 0, 0, 0, 0, 1],
        &[41, 0, 0, 0, 0, 1, 2],
    ] {
        let mut reader = exact_plan::bytes::Reader::new(wire);
        assert!(matches!(
            ce::instruction(&mut reader),
            Err(Trap::Malformed { pc: 0 })
        ));
        assert_eq!(reader.position(), if wire[0] >= 35 { 5 } else { 1 });
    }
}

#[test]
fn audit_nested_json() {
    let mut v = Value::list(vec![]);
    for depth in 1..=130 {
        let mut out = String::new();
        ce::untyped(&v, &mut out);
        assert_eq!(out, "[".repeat(depth) + &"]".repeat(depth));
        v = Value::list(vec![v]);
    }
}

#[test]
fn audit_recursive_validation() {
    for list in [true, false] {
        let mut builder = PlanBuilder::new(0, 1);
        let ty = builder.primitive(TypeKind::Number);
        let mut p = builder.finish().unwrap();
        let row = &mut p.types[ty.0 as usize];
        row.kind = if list {
            TypeKind::List
        } else {
            TypeKind::Option
        };
        row.elem = Some(ty);
        let mut v = if list {
            Value::list(vec![])
        } else {
            Value::Option(None)
        };
        let mut wrong = Value::Number(1.);
        for depth in 0..=130 {
            assert!(
                matches!(
                    ce::check_value(&p, ty, &wrong, false),
                    Err(ce::ValueError::Type)
                ),
                "recursive mismatch {list} {depth}"
            );
            wrong = if list {
                Value::list(vec![wrong])
            } else {
                Value::some(wrong)
            };
            assert!(ce::check_value(&p, ty, &v, false).is_ok(), "{list} {depth}");
            v = if list {
                Value::list(vec![v])
            } else {
                Value::some(v)
            };
        }
    }
}

#[test]
fn audit_leaf_budget() {
    let mut size = ce::ValueSize::container();
    let leaf = Value::str(&"a".repeat(67108865));
    assert!(matches!(
        size.add_value(&leaf, 0),
        Err(Trap::ValueTooLarge { pc: 0 })
    ));
    if overflow_checks() {
        assert!(std::panic::catch_unwind(|| size.remaining()).is_err());
    } else {
        assert_eq!(size.remaining(), (16777214, usize::MAX));
    }
}

#[test]
fn audit_live_order() {
    // This exact comparison also runs in the skip-K negative control.
    assert_eq!(
        ce::strings::order("a", "b"),
        std::cmp::Ordering::Less,
        "expected strict order"
    );
}

#[test]
fn audit_reader_matrix() {
    use exact_plan::{bytes::Reader, Opcode, Operand::*};
    let mut count = 0;
    for byte in 0..=255 {
        for fill in [0, 85, 255] {
            for n in 0..12 {
                let mut wire = vec![fill; n + 1];
                wire[0] = byte;
                let mut r = Reader::new(&wire);
                let result = ce::instruction(&mut r);
                let mut pos = 1;
                let complete = Opcode::from_wire(byte).is_some_and(|op| {
                    for part in op.operands() {
                        let width = match part {
                            U8 | Enum(_) => 1,
                            U16 => 2,
                            F64 => 8,
                            _ => 4,
                        };
                        if wire.len() - pos < width {
                            return false;
                        }
                        pos += width;
                    }
                    true
                });
                assert_eq!(
                    (result.is_ok(), r.position()),
                    (complete, pos),
                    "{wire:02x?}"
                );
                count += 1;
            }
        }
    }
    println!("reader positions checked {count}");
}

// Run the same public-field probes against both packages. Record each operation
// separately so a panic cannot conceal a different result on the next call.
fn field_result<T: std::fmt::Debug>(f: impl FnOnce() -> T) -> String {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .map(|x| format!("{x:?}"))
        .unwrap_or_else(|_| "<panic>".into())
}

#[test]
fn audit_wide_fields() {
    use ce::{QuestionSite as Q, ReadSite as R, Trap::*};
    use exact_plan::Opcode;
    use std::fmt::Write;
    let plan = contract::compile(
        "component Home:\n  state n = 1\n  derive d = n\n  view:\n    text \"x\"\n",
    )
    .unwrap();
    let derive = R::Derive(exact_plan::DerivesId(0));
    let mut trace = String::new();
    let mut wrong = vec![];
    let limit = u32::MAX as usize;
    for pc in [
        limit - 1,
        limit,
        limit + 1,
        limit + 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        for (body, expected) in [
            (&[15, 40][..], StackUnderflow { pc }),
            (&[33, 45, 40][..], Arity { pc, expected: 1 }),
            (
                &[38, 0, 0, 38, 0, 0, 15, 40][..],
                TypeMismatch {
                    pc,
                    op: Opcode::Add,
                },
            ),
        ] {
            let mut steps = ce::lower(body).unwrap();
            for step in &mut steps {
                step.pc = pc;
            }
            let got = field_result(|| {
                ce::run_with_locals(&steps, &plan, &mut Host(Value::Unit), &[Value::Unit])
            });
            writeln!(trace, "step {body:?} {pc} {got}").unwrap();
            if got != format!("Err({expected:?})") {
                wrong.push(got);
            }
        }
        let traps = [
            Malformed { pc },
            StackUnderflow { pc },
            UnwrapNone { pc },
            TypeMismatch {
                pc,
                op: Opcode::Add,
            },
            WriteNotDeclared { pc, slot: u32::MAX },
            BadParam {
                pc,
                index: u16::MAX,
            },
            BadScope {
                pc,
                depth: u16::MAX,
            },
            BadField {
                pc,
                index: u16::MAX,
            },
            BadJump {
                pc,
                target: u32::MAX,
            },
            StringTooLong { pc },
            ValueTooLarge { pc },
            ValueTooDeep { pc },
            RangeCount {
                pc,
                non_finite: true,
            },
            PathParameter { pc },
            IterationLimit { pc },
            Arity {
                pc: 1,
                expected: pc,
            },
            Arity { pc, expected: 2 },
            CallDepth { pc },
            CallLimit { pc },
            NonFiniteKey { pc },
            NonFiniteSourceArgument {
                pc: Some(pc),
                argument: 1,
            },
            NonFiniteSourceArgument {
                pc: Some(17),
                argument: pc,
            },
            NonFiniteSourceArgument {
                pc: None,
                argument: pc,
            },
            MissingCapability {
                pc,
                capability: "width",
            },
            SlotValue {
                slot: pc,
                typed: false,
            },
            Question {
                site: Q::Argument(pc),
                cause: Box::new(CallLimit { pc: 5 }),
            },
            Reader {
                site: R::Resource(pc),
                cause: Box::new(Constraint("key. text")),
            },
        ];
        for trap in traps {
            let built = field_result(|| trap.clone().asking(Q::Argument(pc)));
            let plain = field_result(|| trap.message(&plan));
            let request = field_result(|| trap.request_message(&plan));
            let refused = field_result(|| trap.refused());
            let key = field_result(|| trap.constraint());
            let nested = field_result(|| {
                trap.clone()
                    .asking(Q::Argument(pc))
                    .at(derive)
                    .request_message(&plan)
            });
            writeln!(
                trace,
                "{trap:?} {built} {plain} {request} {refused} {key} {nested}"
            )
            .unwrap();
            if [&built, &refused, &key, &nested]
                .iter()
                .any(|s| s.as_str() == "<panic>")
            {
                wrong.push(format!("{trap:?}"));
            }
        }
    }
    if let Some(path) = std::env::var_os("CE_FIELD_TRACE") {
        std::fs::write(path, &trace).unwrap();
    }
    assert!(wrong.is_empty(), "wide public fields failed: {wrong:?}");
}

#[test]
fn audit_wide_dispatch() {
    fn handler(f: &mut ce::Frame<'_>, step: &Step) -> Result<(), Trap> {
        let mut forwarded = step.clone();
        forwarded.pc = usize::MAX;
        ce::op::add(f, &forwarded)
    }
    let p = Plan::default();
    let mut host = Host(Value::Unit);
    let custom = Step {
        run: handler,
        pc: 7,
        operand: u64::MAX,
    };
    assert_eq!(
        ce::run(&[custom], &p, &mut host),
        Err(Trap::StackUnderflow { pc: usize::MAX })
    );
    let mut steps = ce::lower(&[4, 40]).unwrap();
    steps[0].pc = 1usize << 32;
    let mut seen = vec![];
    let result = ce::run_marked(&steps, &[4, 37], &p, &mut host, &[0], |i, _, _, bind| {
        seen.push((i, bind));
        Ok(None)
    });
    assert_eq!(seen, [(0, false)]);
    assert_eq!(result, Ok(Value::Unit));
}

#[test]
fn audit_string_limit() {
    let mut builder = PlanBuilder::new(0, 1);
    let ty = builder.primitive(TypeKind::String);
    let p = builder.finish().unwrap();
    for n in [0, 67108863, 67108864, 67108865] {
        let value = Value::str(&"x".repeat(n));
        for capture in [false, true] {
            let result = ce::check_value(&p, ty, &value, capture);
            if n == 67108865 && !capture {
                assert!(matches!(result, Err(ce::ValueError::StringTooLong)));
            } else {
                assert!(result.is_ok());
            }
        }
    }
}

#[test]
fn audit_date_month_ends() {
    for (month, last) in [(4, 30), (6, 30), (9, 30), (11, 30), (12, 31)] {
        for d in [last, last + 1] {
            let iso = format!("2023-{month:02}-{d:02}");
            let args = [Value::str(&iso), Value::Number(0.), Value::str("iso")];
            assert_eq!(
                ce::format::format_date(&args),
                Some(Value::str(if d == last { &iso } else { "" }))
            );
        }
    }
}

#[test]
fn audit_wide_operands() {
    let p = Plan::default();
    let mut host = Host(Value::Unit);
    for operand in [1u64 << 32, (1u64 << 32) + 1, u64::MAX] {
        let pc = operand as usize;
        for run in [ce::op::list, ce::op::native_props] {
            let step = Step { run, pc, operand };
            assert_eq!(
                ce::run(&[step], &p, &mut host),
                Err(Trap::StackUnderflow { pc })
            );
        }
        let mut jump = ce::lower(&[29, 5, 0, 0, 0, 40]).unwrap();
        jump[0].operand = operand;
        assert_eq!(ce::run(&jump, &p, &mut host), Err(Trap::NoResult));
        let mut call = ce::lower(&[33, 45, 40]).unwrap();
        call[0].operand = operand;
        assert_eq!(
            ce::run(&call, &p, &mut host),
            Err(Trap::Arity { pc: 0, expected: 1 })
        );
    }
    let mut locals = ce::lower(&[38, 0, 0, 40]).unwrap();
    locals[0].operand = 0x1_0001_0000;
    assert_eq!(
        ce::run_with_locals(&locals, &p, &mut host, &[Value::Unit]),
        Ok(Value::Unit)
    );
}

#[test]
fn audit_callback_positions() {
    let p = Plan::default();
    // The first two instructions produce [Unit]. The callback ends
    // immediately after the last step, so resume needs last.pc as u32 + 1.
    let mut steps = [
        Step {
            run: ce::op::unit,
            pc: 0,
            operand: 0,
        },
        Step {
            run: ce::op::list,
            pc: 1,
            operand: 1,
        },
        Step {
            run: ce::op::map,
            pc: 2,
            operand: 4,
        },
        Step {
            run: ce::op::unit,
            pc: usize::MAX,
            operand: 0,
        },
    ];
    let run = |s: &[Step]| ce::run(s, &p, &mut Host(Value::Unit));
    let outcome = field_result(|| run(&steps));
    assert_eq!(
        outcome,
        if overflow_checks() {
            "<panic>"
        } else {
            "Err(NoResult)"
        }
    );
    steps[3].pc -= 1;
    assert_eq!(run(&steps), Err(Trap::NoResult));
    steps[2].pc = usize::MAX;
    steps[2].run = ce::op::filter;
    assert_eq!(
        run(&steps),
        Err(Trap::TypeMismatch {
            pc: usize::MAX,
            op: exact_plan::Opcode::Filter,
        })
    );
}

// Audit round 3, R4: the public trap and site types print Debug through K.
// The expected texts are Rust's derive, which this test checks on the
// reference crate too.
#[test]
fn audit_debug_forms() {
    use ce::{QuestionSite as Q, ReadSite as R};
    let t = Trap::Reader {
        site: R::Derive(exact_plan::DerivesId(0)),
        cause: Box::new(Trap::Question {
            site: Q::Argument(usize::MAX),
            cause: Box::new(Trap::Constraint("a, (b) {c}")),
        }),
    };
    assert_eq!(
        format!("{t:?}"),
        "Reader { site: Derive(DerivesId(0)), cause: Question { site: Argument(18446744073709551615), cause: Constraint(\"a, (b) {c}\") } }"
    );
    assert_eq!(
        format!("{t:#?}"),
        "Reader {\n    site: Derive(\n        DerivesId(\n            0,\n        ),\n    ),\n    cause: Question {\n        site: Argument(\n            18446744073709551615,\n        ),\n        cause: Constraint(\n            \"a, (b) {c}\",\n        ),\n    },\n}"
    );
    assert_eq!(format!("{:?}", Trap::NoResult), "NoResult");
    assert_eq!(format!("{:#?}", Trap::NoResult), "NoResult");
    assert_eq!(format!("{:#?}", Trap::Malformed { pc: 3 }), "Malformed {\n    pc: 3,\n}");
    assert_eq!(format!("{:?}", Q::Gate), "Gate");
    assert_eq!(format!("{:#?}", Q::Continuation), "Continuation");
    assert_eq!(format!("{:?}", R::Binding(exact_plan::BindingsId(7))), "Binding(BindingsId(7))");
    assert_eq!(format!("{:#?}", R::Region(u32::MAX)), "Region(\n    4294967295,\n)");
    assert_eq!(
        format!("{:?}", Some(Trap::SlotValue { slot: 1, typed: true })),
        "Some(SlotValue { slot: 1, typed: true })"
    );
}

// Round 4, R9 per adapter entry: the call roster and handler tables are
// facade entries of their own. Skipping either must change an answer here.
#[test]
fn audit_call_tables() {
    use exact_plan::{Opcode, Stdlib};
    let unsupported: Vec<&str> = Stdlib::ALL
        .iter()
        .filter(|id| !ce::calls::supports(**id))
        .map(|id| id.name())
        .collect();
    assert_eq!(
        unsupported,
        [
            "t",
            "map",
            "filter",
            "elementFromPoint",
            "elementsFromPoint",
            "querySelectorAll",
            "rangeFrame",
            "sharedFiles"
        ]
    );
    for id in Stdlib::ALL {
        assert_eq!(ce::calls::handler(id).is_some(), ce::calls::supports(id), "{id:?}");
    }
    type H = for<'a, 'b, 'c> fn(&'a mut ce::Frame<'b>, &'c Step) -> Result<(), Trap>;
    let pairs: [(Stdlib, H); 4] = [
        (Stdlib::Length, ce::calls::length),
        (Stdlib::Concat, ce::calls::concat),
        (Stdlib::Top, ce::calls::top),
        (Stdlib::EscapeHtml, ce::calls::escape_html),
    ];
    for (id, want) in pairs {
        let got = ce::calls::handler(id).unwrap();
        assert!(std::ptr::fn_addr_eq(got, want), "{id:?}");
        for (other, _) in pairs.iter().filter(|(o, _)| *o != id) {
            assert!(!std::ptr::fn_addr_eq(ce::calls::handler(*other).unwrap(), want));
        }
    }
    // Every opcode has a handler in the reference, so supported_opcode is
    // true on its whole domain (entries.tsv records why its skip survives).
    assert!(Opcode::ALL.iter().all(|op| ce::supported_opcode(*op)));
}

// Round 4, R12 for markers and question arguments: the reference panics in
// `step.pc + 1` and `n + 1` exactly when the build checks overflow.
#[test]
fn audit_overflow_panics() {
    use ce::QuestionSite as Q;
    let wire = [3, 40];
    let mut steps = ce::lower(&wire).unwrap();
    steps[0].pc = usize::MAX;
    let p = Plan::default();
    let marked = field_result(|| {
        ce::run_marked(&steps, &wire, &p, &mut Host(Value::Unit), &[u32::MAX], |_, _, _, b| {
            assert!(!b);
            Ok(None)
        })
    });
    if overflow_checks() {
        assert_eq!(marked, "<panic>");
    } else {
        assert_eq!(marked, "Ok(Option(None))");
    }
    let plan = exact_plan::Plan::default();
    let source = Trap::NonFiniteSourceArgument {
        pc: None,
        argument: usize::MAX,
    };
    let asked = Trap::Question {
        site: Q::Argument(usize::MAX),
        cause: Box::new(source.clone()),
    };
    for (name, text) in [
        ("message", field_result(|| source.message(&plan))),
        ("request", field_result(|| source.request_message(&plan))),
        ("question", field_result(|| asked.message(&plan))),
    ] {
        assert_eq!(text == "<panic>", overflow_checks(), "{name}: {text}");
    }
}

// Round 4, R9 per binding: a derive evaluated at read time enters a child
// frame whose slot reads check the owner's cut, and leaves it on success.
struct Nested {
    p: Plan,
    region: u16,
}
impl Scope for Nested {
    fn slot(&mut self, _: SlotsId, _: usize) -> Result<Value, Trap> {
        Ok(Value::Number(7.0))
    }
    fn executable(&self, id: u32) -> Option<std::rc::Rc<[Step]>> {
        let body = self.p.code(self.p.derives[id as usize].body);
        Some(ce::lower(body).unwrap().into())
    }
    fn cut(&self, region: Option<u32>) -> Option<u16> {
        match region {
            None => Some(1),
            Some(5) => Some(self.region),
            Some(_) => None,
        }
    }
}

#[test]
fn audit_nested_derive_cut() {
    let mut p = contract::compile(
        "component Home:\n  state n = 1\n  derive d = n\n  view:\n    text \"x\"\n",
    )
    .unwrap();
    p.arms.push(exact_plan::ArmsRow {
        region: exact_plan::RegionsId(5),
    });
    let arm = exact_plan::ArmsId(p.arms.len() as u32 - 1);
    p.slots[0].owner = Some(arm);
    p.derives[0].unsettled = true;
    p.derives[0].owner = None;
    let top = ce::lower(&[exact_plan::Opcode::LoadDerive as u8, 0, 0, 0, 0, 40]).unwrap();
    let body = ce::lower(p.code(p.derives[0].body)).unwrap();
    let pc = body[0].pc;
    for (region, expected) in [
        (1, Ok(Value::Number(7.0))),
        (2, Ok(Value::Number(7.0))),
        (0, Err(Trap::BadScope { pc, depth: 0 })),
    ] {
        let plan = p.clone();
        let mut scope = Nested { p: p.clone(), region };
        assert_eq!(ce::run(&top, &plan, &mut scope), expected, "region cut {region}");
        // The same read at the root frame does not check the cut.
        assert_eq!(ce::run(&body, &plan, &mut scope), Ok(Value::Number(7.0)));
    }
}
