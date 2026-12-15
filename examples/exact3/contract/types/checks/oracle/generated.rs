// Inputs at the Rust API are UTF-8 strings, typed syntax, and numbers.
// Use all MIDI status and data octets, including embedded zero and
// out-of-range numbers. No byte is converted to text before comparison.
use crate::{checks as stock, ported as k, ComponentTypes, Scope, Shapes, Sink, Ty, Types};
use contract_syntax::{Attr, Binding, Expr, FnDecl, Node, Owner, Span, TypeExpr};
use exact_plan::Stdlib;

fn site(i: u32) -> Span {
    Span::at(i, 2, i, i + 1)
}
fn leaf(seed: u32, s: &str, i: u32) -> Expr {
    match seed % 6 {
        0 => Expr::Str(s.into(), site(i)),
        1 => Expr::Str("auto".into(), site(i)),
        2 => Expr::Bool(seed & 8 != 0, site(i)),
        3 => Expr::None(site(i)),
        _ => Expr::Number(seed as f64, site(i)),
    }
}
fn decision(e: &Expr, scope: &Scope, s: &Shapes, glass: bool) {
    let a = stock::value_probe(e, scope, s, glass);
    let b = k::value_probe(e, scope, s, glass);
    assert_eq!(a, b, "value {glass} {e:?}");
}

pub fn run() {
    let scope = Scope::default();
    let mut s = Shapes::default();
    s.map.insert(
        "R".into(),
        vec![("x".into(), Ty::String), ("data".into(), Ty::Number)],
    );
    let mut f = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let types = Types::default();
    let mut c = f.components[0].clone();
    let mut state = 0xc09e50abu32;
    let mut count = 0;
    let at = site(1);
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = state;
        let name = match i % 13 {
            0 => "".to_owned(),
            1 => "boolean".to_owned(),
            2 => "dAta".into(),
            3 => "slice".into(),
            4 => "a\0雪?".into(),
            5 => "a\nb\r\t".into(),
            6 => "data".into(),
            7 => "x".into(),
            8 => format!("{:x}%", x),
            9 => format!("{}e{}%", x, i % 650),
            10 => format!("\"USD\"{x}"),
            _ => format!("k{x}{}", char::from_u32(x % 128).unwrap()),
        };
        let scalar = |j| match j % 6 {
            0 => Ty::Number,
            1 => Ty::String,
            2 => Ty::Unknown,
            3 => Ty::Bool,
            4 => Ty::Record(name.clone()),
            _ => Ty::Enum(vec!["".into(), name.clone()]),
        };
        let make = |j: u32| match j % 5 {
            0 => Ty::List(Box::new(scalar(j >> 4))),
            1 => Ty::BoundedList(Box::new(scalar(j >> 4)), j % 255 + 1),
            2 => Ty::Option(Box::new(scalar(j >> 4))),
            _ => scalar(j >> 4),
        };
        let a = make(x);
        let b = make(x >> 12);
        assert_eq!(
            stock::can_unify(&a, &b),
            k::can_unify(&a, &b),
            "{a:?} {b:?}"
        );
        let func = [
            Stdlib::IsEmpty,
            Stdlib::At,
            Stdlib::First,
            Stdlib::ToString,
            Stdlib::Length,
            Stdlib::FormatNumber,
        ][i as usize % 6];
        let spec = [
            "any",
            "number",
            "string",
            "list",
            "bool",
            "number[]",
            "number?",
            name.as_str(),
        ][(x >> 6) as usize % 8];
        assert_eq!(
            stock::roster_accepts(func, spec, &a),
            k::roster_accepts(func, spec, &a),
            "{func:?} {spec:?} {a:?}"
        );
        assert_eq!(
            stock::roster_spelling(func, spec),
            k::roster_spelling(func, spec),
            "{func:?} {spec:?}"
        );
        let params = [spec, &name, "number?", ""];
        let params = &params[..(x >> 12) as usize % 5];
        let given = if i % 8 == 0 { usize::MAX } else { x as usize };
        assert_eq!(
            stock::call_arity(&name, given, params),
            k::call_arity(&name, given, params),
            "{i} {name:?} {params:?}"
        );
        assert_eq!(
            s.unknown_field("R", &name, at),
            s.generated_unknown_field("R", &name, at),
            "{name:?}"
        );
        assert_eq!(
            stock::option_compare_error(&a, &b, at),
            k::option_compare_error(&a, &b, at),
            "{a:?} {b:?}"
        );
        let n = (x >> 24) % 13;
        let nums = (0..n)
            .map(|j| {
                let v = if j == 0 {
                    i & 255
                } else {
                    x.rotate_left(j * 5) & (if i % 4 == 0 { 127 } else { 255 })
                };
                let value = match (i + j) % 47 {
                    0 => -0.,
                    1 => -1.,
                    2 => 256.,
                    3 => v as f64 + 0.5,
                    _ => v as f64,
                };
                Expr::Number(value, site(10 + j))
            })
            .collect();
        let args = [Expr::Str(name.clone(), site(2)), Expr::List(nums, site(3))];
        let cmd = |name: &str, args: &[Expr]| {
            assert_eq!(
                stock::check_command(name, args, &scope, &s, "App", at),
                k::check_command(name, args, &scope, &s, "App", at),
                "{i} {name} {args:?}"
            );
        };
        cmd("sendMIDI", &args);
        cmd("setRootFontSize", &args[..1]);
        let e = Expr::Ternary(
            Box::new(Expr::Bool(true, at)),
            Box::new(leaf(x, &name, 4)),
            Box::new(leaf(x >> 16, &name, 5)),
            site(3),
        );
        decision(&e, &scope, &s, i & 1 != 0);
        let attr = Attr {
            name: ["class", "glassGroup", "press", "padding"][i as usize % 4].into(),
            value: e,
            span: site(2),
            written: true,
        };
        assert_eq!(
            stock::check_attr(&attr, &scope, &s),
            k::check_attr(&attr, &scope, &s),
            "{attr:?}"
        );
        let mut before = Sink::default();
        let mut after = Sink::default();
        let nodes = [Node::Element {
            tag: "input".into(),
            positional: vec![Expr::Ident(name.clone(), site(7))],
            attrs: vec![attr],
            children: vec![],
            instance: 0,
            span: at,
        }];
        stock::check_view(&nodes, &scope, &s, &mut before);
        k::check_view(&nodes, &scope, &s, &mut after);
        assert_eq!(before.errors, after.errors, "{nodes:?}");
        f.fns.clear();
        for (j, key) in ["f", "g", &name].into_iter().enumerate() {
            let callee = ["g", &name, "f", "external"][(x >> (j * 2)) as usize % 4];
            f.fns.push(FnDecl {
                name: key.into(),
                params: vec![],
                ret: TypeExpr::Named("number".into(), at),
                body: Expr::Call(callee.into(), vec![], at),
                span: site(2 + j as u32),
            });
        }
        assert_eq!(
            stock::check_function_cycles(&f),
            k::check_function_cycles(&f),
            "{} {:?}",
            i,
            f.fns
        );
        c.states = vec![Binding {
            name: name.clone(),
            expr: leaf(x, &name, 5),
            span: at,
        }];
        let owners = [
            [Owner::Root],
            [Owner::Instance],
            [Owner::Arm { tag: x, arm: 1 }],
        ][i as usize % 3];
        let mut ct = ComponentTypes::default();
        ct.slots = vec![Ty::Unknown];
        let mut actual = ct.clone();
        let left = stock::infer_owned_state_initializers(&c, &mut ct, &types, Some(&owners));
        let right = k::infer_owned_state_initializers(&c, &mut actual, &types, Some(&owners));
        assert_eq!(
            (left, ct.slots),
            (right, actual.slots),
            "{owners:?} {:?}",
            c.states
        );
        count += 1;
    }
    println!("{count}");
}
