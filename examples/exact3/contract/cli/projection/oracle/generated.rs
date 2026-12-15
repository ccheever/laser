// Compare the public writers on generated ASTs and both byte readers
// on mixed valid and malformed inputs. Seed, index and bytes identify
// the first disagreement without retaining the entire stream.
use crate::{resolved_use::ffi, tests_json};
use contract_syntax::*;
use exact_plan::{Code, NodesId};

pub fn run() {
    let mut state = 0x51dea571_u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut plan = reference::compile("component App\n  view\n    text \"x\"\n").unwrap();
    let packed = crate::resolved_use::UseViews::new(&plan);
    let words = packed.words;
    let mut invalid = 0;
    let mut unknown = 0;
    let mut count = 0;
    let mut check = [0; 1024];
    let mut steps = [0; 128];
    let mut mem = [0; 128];
    let mut heap = [0; 1024];
    let mut text = String::new();
    let mut code = Vec::new();
    let mut raw = Vec::new();
    let mut expected = String::new();
    for i in 0..1_000_000u32 {
        let word = next();
        text.clear();
        for _ in 0..(word >> 28) {
            let n = next();
            text.push(match n & 7 {
                0 => '\n',
                1 => '\\',
                2 => '"',
                3 => '\r',
                4 => char::from((n >> 24) as u8),
                _ => char::from_u32((n >> 8) % 0x110000).unwrap_or('�'),
            })
        }
        raw.clear();
        raw.extend(text.as_bytes());
        if i % 4 == 0 {
            raw.push((i >> 2) as u8)
        }
        for response in [false, true] {
            let n = ffi::cli_projection_quote(&raw, response, &mut check).unwrap();
            if let Ok(s) = std::str::from_utf8(&raw) {
                expected.clear();
                if response {
                    expected = serde_json::to_string(s).unwrap()
                } else {
                    super::q(s, &mut expected)
                }
                assert_eq!(n, expected.len() as i64, "quote {i} {raw:?}");
                assert_eq!(
                    &check[..n as usize],
                    expected.as_bytes(),
                    "quote {i} {raw:?}"
                );
            } else {
                assert_eq!(n, -2, "invalid {i} {raw:?}");
                if response {
                    invalid += 1
                }
            }
        }
        let span = Span::point(word, i);
        let mut value = Expr::Str(text.clone(), span);
        if i % 2 == 0 {
            value = Expr::Number((word as i32) as f64 / 256.0, span)
        }
        for _ in 0..(word >> 30) {
            value = Expr::List(vec![value, Expr::Bool(i & 2 != 0, span)], span)
        }
        let t = [TestDecl {
            span,
            name: text.clone(),
            hosts: vec![],
            steps: vec![Step::ExpectState {
                name: "x".into(),
                comparison: StateComparison::In,
                value,
                span,
            }],
        }];
        let a = [PropertyDecl {
            span,
            kind: PropertyKind::Clock,
            name: text.clone(),
            lines: vec![PropertyLine {
                span,
                form: PropertyForm::Expr(Expr::Str(text.clone(), span)),
            }],
        }];
        assert_eq!(
            reference::tests_json(&t),
            tests_json::tests_json(&t),
            "test {i} {t:?}"
        );
        assert_eq!(
            reference::authored_json(&t, &a),
            tests_json::authored_json(&t, &a),
            "properties {i} {a:?}"
        );

        // The result of a raw expression may be non-finite. Compare
        // numeric NaNs by class, all other wire payloads byte for byte.
        code.clear();
        code.push(0);
        code.extend(((word as i32) as f64).to_le_bytes());
        code.push(0);
        code.extend(((next() as i32) as f64).to_le_bytes());
        code.push(15 + (i % 12) as u8);
        match i % 8 {
            0 => code.push((i >> 3) as u8),
            1 => code.extend([37, 38, 0, 0, 39]),
            2 => code.extend([5, 32]),
            3 => code.extend([14, 1, 0, 0, 0]),
            4 => code.extend([33, 4]),
            5 => code.truncate((word % 19) as usize),
            6 => code.extend([6, 0, 0, 0, 0]),
            _ => (),
        }
        code.push(40);
        plan.code.to_mut().clear();
        plan.code.to_mut().extend(&code);
        let views = reference::resolved_use::UseViews::new(&plan);
        let node = views.resolve(NodesId(0), None).unwrap();
        let c = Code {
            offset: 0,
            len: code.len() as u32,
        };
        let want = node.literal_value(c);
        let v = ffi::cli_resolved_node_literal_value(
            &words,
            &code,
            &[0, u32::MAX, 0],
            0,
            c.len,
            &mut steps,
            &mut mem,
            &mut heap,
        )
        .unwrap();
        if let Some(value) = want {
            let start = v as u32 as usize;
            let got = &heap[start..start + (v >> 32) as usize];
            if value.as_number().is_some_and(f64::is_nan) {
                assert_eq!(got[0], 0);
                assert!(f64::from_le_bytes(got[1..].try_into().unwrap()).is_nan());
            } else {
                assert_eq!(value.to_bytes(), got, "literal {i} {code:?}")
            }
        } else {
            unknown += 1;
            assert_eq!(v, 0, "refusal {i} {code:?}");
        }
        count += 1;
    }
    println!("seed 51dea571 cases {count} invalid {invalid} unknown {unknown}");
}

// Keep a valid plan owner while varying argument spelling, mounted use,
// operand size, terminator and every opcode byte.
pub fn mounts() {
    use exact_plan::ComponentUsesId;
    use reference::{ComponentTier, compile_at_tier};
    let mut p = compile_at_tier(include_str!("badge.contract"), ComponentTier::Defs).unwrap();
    let prop = p.component_defs[0].props.start;
    let name = p.derives[prop as usize].name.0 as usize;
    let site = reference::resolved_use::UseViews::new(&p)
        .nodes()
        .find(|n| n.use_id.is_some())
        .unwrap()
        .node;
    let offset = p.code.len() as u32;
    let mut state = 0xbb7b5482_u32;
    let mut count = 0;
    let mut hits = 0;
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let label = match i % 8 {
            0 => String::new(),
            1 => "one:colon".into(),
            2 => "::".into(),
            3 => format!("m::q::🐦:{state}"),
            _ => format!("p::{state}"),
        };
        p.strings.set(name, &label);
        let bytes = p.code.to_mut();
        bytes.truncate(offset as usize);
        bytes.push(if i % 4 == 0 { (i >> 2) as u8 } else { 7 });
        bytes.extend(prop.to_le_bytes());
        if i % 4 == 1 {
            bytes.truncate(offset as usize + (state >> 29).min(5) as usize)
        }
        if i % 4 == 2 {
            bytes.push((state >> 24) as u8)
        }
        if state >> 31 != 0 {
            bytes.push(40)
        }
        let code = Code {
            offset,
            len: bytes.len() as u32 - offset,
        };
        let call = Some(ComponentUsesId((state >> 24) & 1));
        let a = reference::resolved_use::UseViews::new(&p);
        let b = crate::resolved_use::UseViews::new(&p);
        let n = a.resolve(site, call).unwrap();
        let k = b.resolve(site, call).unwrap();
        let want = n.argument_alias(code);
        let got = k.argument_alias(code);
        assert_eq!(want, got, "alias {i} {label:?} {:?}", p.code(code));
        assert_eq!(
            n.argument_alias_in(code, None),
            k.argument_alias_in(code, None),
            "scope {i} {label:?} {:?}",
            p.code(code)
        );
        assert_eq!(n.argument(prop), k.argument(prop), "argument {i} {label:?}");
        assert_eq!(n.test_id(), k.test_id(), "id {i} {label:?}");
        hits += usize::from(want.is_some());
        count += 1;
    }
    println!("seed bb7b5482 cases {count} aliases {hits}");
}
