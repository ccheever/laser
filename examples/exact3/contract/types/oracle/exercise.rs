// Rust API observations that must change if a lead binding is bypassed.
use crate::{
    frame, literals, placeholder, records, shadows, strings, url, ComponentTypes, Ref, Scope,
    Shapes, Sink, Ty, TypeError,
};
use contract_syntax::{parse, Expr, Span};
pub fn run() {
    let source = "component Shop\n  state total = 1\n  derive due = total + 2\n  action take(amount: number)\n    total = amount\n  view\n    text \"pay\"\n";
    for module in [
        "type Row = { value: number }\nfn read(r: Row) -> number = r.value\n",
        "type Row = { value: number }\ntype Row = { y: number }\n",
        "fn read(x: number) -> number = x\nfn read(y: number) -> number = y\n",
        "fn wrong(x: number) -> string = x\n",
        "fn first(x: number) -> number = second(x)\nfn second(x: number) -> number = x\n",
        "fn first(x: number) -> string = x\nfn first(x: number) -> number = x\n",
    ] {
        let input = parse(module).unwrap();
        match crate::check_declarations(&input, None) {
            Ok(s) => println!("declarations {:?} {:?}", s.declared, s.fns),
            Err(e) => println!("declaration error {e:?}"),
        }
    }
    let component_file = parse(source).unwrap();
    let checked = crate::check_all(&component_file, false, |_| false, None).unwrap();
    let scope = checked
        .types
        .component_scope(&checked.expanded.root, &checked.types.components[0]);
    for name in ["total", "due", "take", "missing"] {
        println!("{name} {:?}", scope.lookup(name));
    }
    let span = Span::point(8, 1);
    for source in ["exactAccount", "exactDelivery", "exactSignOut", "test"] {
        let mut ct = ComponentTypes::default();
        for (args, ret) in [
            (vec![Ty::Unknown, Ty::Bool], Ty::Unknown),
            (vec![Ty::String, Ty::Number], Ty::Number),
            (vec![Ty::Number, Ty::Bool], Ty::String),
            (vec![Ty::Number, Ty::Bool], Ty::Bool),
            (vec![], Ty::Unknown),
        ] {
            let r = crate::record_source(&mut ct, source, args, ret, span);
            println!("source signature {r:?} {:?}", ct.sources.get(source));
        }
    }
    let num = Expr::Number(33., span);
    let text = |s: &str| Expr::Str(s.into(), span);
    let empty = Scope::default();
    let no_shapes = Shapes::default();
    for t in [
        Ty::Enum(vec!["red".into()]),
        Ty::String,
        Ty::Number,
        Ty::Unknown,
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Number, Ty::List(Box::new(Ty::Unknown))])),
        Ty::Action(Some(vec![
            Ty::Option(Box::new(Ty::String)),
            Ty::BoundedList(Box::new(Ty::Bool), 3),
        ])),
    ] {
        println!("predicates {} {}", t.is_string(), t.is_complete());
    }
    for x in [
        Expr::None(span),
        Expr::List(vec![], span),
        Expr::Some(Box::new(Expr::None(span)), span),
        Expr::List(
            vec![Expr::None(span), Expr::Some(Box::new(num.clone()), span)],
            span,
        ),
        Expr::Hole(span),
        num.clone(),
    ] {
        println!(
            "source {:?}",
            crate::source_argument(&x, "profile", &empty, &no_shapes)
        );
    }
    for name in ["number", "string", "missing"] {
        let decl = contract_syntax::TypeExpr::Named(name.into(), span);
        println!(
            "prop {:?}",
            crate::ascribe(&Ty::Number, &num, &decl, &no_shapes, span, &empty)
        );
    }
    for decl in [Ty::Enum(vec!["red".into()]), Ty::String, Ty::Bool] {
        println!(
            "fit {:?}",
            crate::fits(&decl, &Ty::String, &text("red"), &empty, &no_shapes)
        );
    }
    for e in [
        Expr::Ident("total".into(), span),
        Expr::Ident("unknown".into(), span),
        Expr::Ident("no-such".into(), span),
        Expr::Member(Box::new(num.clone()), "size".into(), span),
        Expr::Member(Box::new(num.clone()), "zzz".into(), span),
        Expr::Template(
            vec![contract_syntax::TemplatePart::Expr(Expr::None(span))],
            span,
        ),
        Expr::Ternary(
            Box::new(num.clone()),
            Box::new(num.clone()),
            Box::new(num.clone()),
            span,
        ),
        Expr::Ternary(
            Box::new(Expr::Bool(true, span)),
            Box::new(num.clone()),
            Box::new(text("x")),
            span,
        ),
    ] {
        println!("atom {:?}", crate::infer(&e, &scope, &checked.types.shapes));
        let mut memo = std::collections::HashMap::new();
        let recorded =
            crate::infer_recording_ternaries(&e, &scope, &checked.types.shapes, &mut memo);
        println!("recorded {recorded:?} {:?}", memo.get(&(&e as *const Expr)));
    }
    for op in [
        contract_syntax::BinOp::Add,
        contract_syntax::BinOp::Sub,
        contract_syntax::BinOp::And,
        contract_syntax::BinOp::Le,
        contract_syntax::BinOp::Eq,
    ] {
        for left in [
            num.clone(),
            text("total"),
            Expr::Bool(true, span),
            Expr::Hole(span),
        ] {
            let e = Expr::Binary(op, Box::new(left), Box::new(num.clone()), span);
            println!("inferred {:?}", crate::infer(&e, &empty, &no_shapes));
        }
    }
    for op in [contract_syntax::UnOp::Neg, contract_syntax::UnOp::Not] {
        let e = Expr::Unary(op, Box::new(num.clone()), span);
        println!("unary {:?}", crate::infer(&e, &empty, &no_shapes));
    }
    let sink = url::UrlSink::Href;
    println!(
        "{:?}",
        url::admit_url_scheme("javascript:alert()", sink, &[])
    );
    println!("{:?}", url::allowed_schemes(sink, &["mine"]));
    println!("{}", url::allowed_schemes_pattern(sink, &["mine"]));
    println!("{}", url::runtime_safe_href_js(&["mine"]));
    println!("{:?}", url::normalize_http_origin("https://EXAMPLE.com/a"));
    println!(
        "{:?}",
        literals::literal_argument("formatDate", 1, "\"short\" | \"long\"", &text("other"))
    );
    println!(
        "{:?}",
        literals::digits_argument("formatNumber", 2, ("0", "2"), &num)
    );
    println!(
        "{:?}",
        literals::currency_code(&[num.clone(), text("currency")], span)
    );
    println!("{}", literals::edit_distance("abc", "xy"));
    let mut scope = Scope::default();
    let mut local = frame::Frame::new(
        (0..28)
            .map(|i| (format!("k{i}"), Ref::Param(i), Ty::String))
            .collect(),
        false,
    );
    local.push_name(("new".into(), Ref::Slot(0), Ty::Bool));
    println!(
        "{:?} {:?} {:?}",
        local.find("new"),
        local.find("k19"),
        local.find("missing")
    );
    println!("{}", local.index_ready());
    let mut branch = Scope::default();
    branch.push(vec![("name".into(), Ref::Slot(0), Ty::Unit)]);
    let clone = branch.clone();
    println!("{:?}", branch.lookup("name"));
    branch.retype(0, Ty::Action(Some(vec![Ty::List(Box::new(Ty::String))])));
    println!("{:?} {:?}", branch.lookup("name"), clone.lookup("name"));
    scope.push_each_of("i", Some("j"), Ty::List(Box::new(Ty::String)));
    scope.push_some_of("opt", Ty::Option(Box::new(Ty::Number)));
    scope.push_none();
    scope.push_let("answer", 4, Ty::Bool);
    for name in ["i", "j", "opt", "answer"] {
        println!("{:?}", scope.lookup(name));
    }
    let mut sink = Sink::default();
    let err = |i| TypeError {
        id: "type-argument",
        message: format!("err{i}"),
        span: Span::point(i, 1),
    };
    sink.push(err(1));
    println!("{:?}", sink.keep(Err(err(2))));
    sink.keep_unit(Err(err(3)));
    println!("{:?}", sink.errors);
    let mut scratch = Sink::default();
    scratch.errors.push(err(1));
    scratch.errors.push(err(2));
    scratch.errors.push(err(3));
    scratch.errors.push(err(4));
    scratch.errors.retain(|x| x.span.line != 2);
    println!("{:?}", scratch.errors.split_off(2));
    println!("{:?}", scratch.errors);
    let make_hole = |label: &str| crate::holes::HoleInfo {
        context: label.into(),
        expected: "string".into(),
        in_scope: vec![
            ("α".into(), "option<number>".into()),
            ("name".into(), "string".into()),
        ],
        candidates: vec!["name".into(), "".into()],
    };
    scratch.holes.insert(span, make_hole("other"));
    scratch.holes.insert(Span::point(1, 2), make_hole("first"));
    println!("{:?}", scratch.holes);
    println!("{:?}", scratch.holes.contains_key(&span));
    scratch
        .holes
        .entry(span)
        .or_insert_with(|| panic!("existing hole replaced"));
    scratch.holes.insert(span, make_hole("last"));
    println!("{:?}", scratch.holes);
    sink.surfaces = Some(Default::default());
    sink.surface_arguments(1, span, vec![Ty::Number]);
    sink.surface_arguments(2, span, vec![Ty::String]);
    sink.surface_arguments(5, span, vec![]);
    sink.surface_arguments(5, span, vec![Ty::Bool]);
    sink.surface_arguments(5, span, vec![]);
    sink.surface_arguments(3, span, vec![]);
    let args = vec![
        Ty::Enum(vec!["one".into(), "é".into()]),
        Ty::TaggedEnum("E".into()),
        Ty::Id("User".into(), contract_syntax::IdCarrier::String),
        Ty::Id("User".into(), contract_syntax::IdCarrier::Number),
        Ty::Option(Box::new(Ty::List(Box::new(Ty::BoundedList(
            Box::new(Ty::Record("R".into())),
            u32::MAX,
        ))))),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Bool, Ty::Unknown, Ty::Unit])),
    ];
    sink.surface_arguments(4, span, args.clone());
    sink.surface_arguments(4, span, args.clone());
    let types = ComponentTypes {
        surfaces: sink.surfaces.unwrap(),
        ..Default::default()
    };
    println!(
        "{:?} {}",
        types.surface_arguments(2, span),
        types == types.clone()
    );
    assert_eq!(types.surface_arguments(4, span), Some(args.as_slice()));
    assert_eq!(types.surface_arguments(3, span), Some(&[][..]));
    assert_eq!(types.surface_arguments(5, span), None);
    println!("{:?}", types.surfaces);
    let table = strings::Strings {
        base: "fr".into(),
        tables: [
            ("de".into(), Default::default()),
            ("fr".into(), [("hi".into(), "salut".into())].into()),
        ]
        .into(),
    };
    println!(
        "{:?} {}",
        table.base_table(),
        strings::is_text_call("t", &scope)
    );
    let mut s = Shapes::default();
    s.strings = Some(std::sync::Arc::new(table));
    println!(
        "{:?}",
        strings::check_call(&[text("unknown")], span, &scope, &s)
    );
    println!("{:?}", strings::set_locale_args(&[], &scope, &s, span));
    println!("{:?}", placeholder::zero(&Ty::String, &s));
    println!(
        "{:?}",
        placeholder::materialize(&Ty::Bool, &[], &s, "a", span)
    );
    let file=parse("type A = { a: bool, b: number }\ntype B = { a: bool, b: number }\ncomponent App\n  state v = 0\n  action sortBy(key)\n    v = key\n  view\n    text \"s\"\n").unwrap();
    shadows::declare(&file, &mut s);
    println!(
        "{:?} {:?}",
        s.shadows,
        shadows::note("sortBy", Some("App"), &s)
    );
    for name in ["A", "B"] {
        s.declared.insert(name.into());
        s.map.insert(
            name.into(),
            vec![("a".into(), Ty::Bool), ("b".into(), Ty::Number)],
        );
    }
    let a = Ty::Record("A".into());
    scope.push(vec![("r".into(), Ref::Param(0), a.clone())]);
    let x = Expr::Ident("r".into(), span);
    println!("{:?} {:?}", s.member(&a, "b"), s.field("A", "other"));
    println!(
        "{} {:?}",
        records::is_record_call("A", &s),
        records::base(&[num.clone()])
    );
    println!("{:?}", records::infer_record("A", &[], span, &scope, &s));
    println!(
        "{:?}",
        records::infer_record_update(
            &x,
            &[Expr::NamedArg("b".into(), Box::new(num), span)],
            span,
            &scope,
            &s
        )
    );
    println!("{:?}", s.record_update_shape(span));
    println!("{:?}", s.record_update_shape(Span::point(15, 1)));
    let mut e = err(5);
    e.message = "expects `A`, given `B`".into();
    records::nominal(&mut e, &s, &file);
    println!("{}", e.message);
}

mod refinement_inputs {
    include!("refinement_inputs.rs");
}

pub fn refinement_examples(path: &std::path::Path) {
    let result = refinement_inputs::cases(path, |file| {
        match crate::check_all(file, false, |_| false, None) {
            Ok(v) => format!("ok {:?}", v.types.components),
            Err(errors) => format!("refused {errors:?}"),
        }
    });
    print!("{result}");
}
