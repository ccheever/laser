use super::{ca::*, hex, Doc};
use contract_syntax::*;
use PropertyValue as V;
fn probe(f: &File, e: &Expanded, ps: &[PropertyDecl]) {
    let mut d = Doc::supplied(f, e);
    d.add_properties(ps);
    let mut out = vec![];
    for check in check_suggestions(e, f, ps) {
        match check {
            SuggestionCheck::Keep => out.push(0),
            SuggestionCheck::Widen(v) => {
                out.push(1);
                for n in v {
                    out.push(1);
                    out.extend(n.bytes().map(|b| if b==0 {254} else {b}));
                    out.push(0)
                }
                out.push(0)
            }
            SuggestionCheck::Drop { rule, reason } => {
                out.push(2);
                out.extend(rule.as_bytes());
                out.push(0);
                out.extend(reason.bytes().map(|b| if b==0 {254} else {b}));
                out.push(0)
            }
        }
    }
    println!("22:{}:{}", hex(&d.data), hex(&out))
}
pub(super) fn prop(kind: PropertyKind, form: PropertyForm) -> PropertyDecl {
    let span = Span::point(1, 1);
    PropertyDecl {
        name: "case".into(),
        span,
        kind,
        lines: vec![PropertyLine { form, span }],
    }
}
pub fn cases() {
    let file=parse("component App\n  state x = 1\n  state n = 2\n  action go\n    n = 3\n  view\n    text n\n").unwrap();
    let mut expanded=expand(&file).unwrap();
    for owners in [vec![],vec![Owner::Root],vec![Owner::Root, Owner::Instance],vec![Owner::Arm{tag:1,arm:0},Owner::Root],vec![Owner::Root,Owner::Arm{tag:2,arm:1}]] {
        expanded.owners=owners;
        probe(&file,&expanded,&[prop(PropertyKind::After("go".into()),PropertyForm::OnlyWrites(vec!["x".into()]))]);
    }

    let f=parse("component App\n  state mode = \"a\"\n  action go\n    mode = \"b\u{301}\u{200b}\"\n  view\n    text mode\n").unwrap();
    let e=expand(&f).unwrap();
    probe(&f,&e,&[prop(PropertyKind::Always,PropertyForm::Hold{name:"mode".into(),test:PropertyTest::In(vec![V::String("a".into()),V::String("c".into())])})]);

    for (initial, expr) in [
        ("0", "n + 1"),
        ("0", "identity(x)"),
        ("0", "n"),
        ("0", "-1"),
        ("0", "-0"),
        ("0.1", "42"),
        ("0", "performanceNow()"),
        ("0", "floor(performanceNow())"),
        ("0", "[1, 2].length"),
        ("0", "max(0, n)"),
        ("0", "n * 2"),
        ("true", "n == false"),
        ("none", "some(0)"),
        ("\"a\"", "\"hello\""),
        ("0", "true ? 1 : 2"),
        ("0", "x"),
        ("0", "missing"),
        ("0", "n - 1"),
    ] {
        let src=format!("component App\n  state n = {initial}\n  derive mirror = n\n  action write(x: number)\n    n = {expr}\n  view\n    button \"run\" press=write(1)\n");
        let src=if expr.starts_with("identity") {format!("fn identity(a: number) -> number = a\n{src}")} else {src};
        let f = parse(&src).unwrap();
        let e = expand(&f).unwrap();
        let mut ps = vec![];
        for name in ["n", "mirror", "missing"] {
            for test in [
                PropertyTest::Whole,
                PropertyTest::In(vec![
                    V::Number(0.),
                    V::Number(1.),
                    V::Bool(true),
                    V::String("a".into()),
                    V::None,
                ]),
                PropertyTest::Stays(V::Number(1.)),
            ] {
                ps.push(prop(
                    PropertyKind::Always,
                    PropertyForm::Hold {
                        name: name.into(),
                        test,
                    },
                ))
            }
        }
        probe(&f, &e, &ps)
    }
    for body in [
        "n = 1",
        "n = 1\n    m = 2",
        "copyText(\"ok\")",
        "absent()",
        "send saved = keep(1)",
        "other()",
    ] {
        let src=format!("component App\n  state n = 0\n  state m = 0\n  action go\n    {body}\n  action other\n    n = 0\n  view\n    button \"run\" press=go\n");
        let f = parse(&src).unwrap();
        let mut e = expand(&f).unwrap();
        let mut ps = vec![];
        for k in [
            PropertyKind::After("go".into()),
            PropertyKind::Clock,
            PropertyKind::Always,
            PropertyKind::After("missing".into()),
        ] {
            for names in [vec![], vec!["n".into()], vec!["z".into()]] {
                ps.push(prop(k.clone(), PropertyForm::OnlyWrites(names)))
            }
        }
        probe(&f, &e, &ps);
        e.root.actions[0].body.insert(
            0,
            Stmt::Command {
                name: "go".into(),
                args: vec![],
                span: e.root.span,
            },
        );
        probe(&f, &e, &ps)
    }
}

pub fn budgets() {
    let test = |f:&File| {
        let e=expand(f).unwrap();
        let tests=[PropertyTest::Whole, PropertyTest::In(vec![V::Number(1.),V::Number(-1.)])];
        let ps:Vec<_>=tests.into_iter().map(|test|prop(PropertyKind::Always,PropertyForm::Hold{name:"n".into(),test})).collect();
        probe(f,&e,&ps)
    };
    for depth in [127,128,129] {
        let mut f=parse("component App\n  state n = 1\n  view\n    text n\n").unwrap();
        let at=f.components[0].span;
        let mut e=Expr::Number(1.,at);
        for _ in 1..depth {e=Expr::Unary(UnOp::Neg,Box::new(e),at)}
        f.components[0].states[0].expr=e;
        test(&f);
    }
    // Counting a call and its body, cost(0)=2 and cost(i)=2+2*cost(i-1).
    // The condition is skipped by the abstract interpreter.
    let mut functions="fn branch0() -> number = 1\n".to_string();
    for i in 1..=10 {
        let j=i-1;
        functions+=&format!("fn branch{i}() -> number = true ? branch{j}() : branch{j}()\n");
    }
    for pad in 1..=3 {
        let mut f=parse(&format!("{functions}component App\n  state n = branch10()\n  view\n    text n\n")).unwrap();
        let at=f.components[0].span;
        let n=&mut f.components[0].states[0].expr;
        for _ in 0..pad {*n=Expr::Unary(UnOp::Neg,Box::new(n.clone()),at)}
        test(&f);
    }
    for count in [31,32,33] {
        let mut src="component App\n  state n = 0\n  action go\n".to_string();
        for i in 1..count {src+=&format!("    n = {i}\n")}
        test(&parse(&(src+"  view\n    text n\n")).unwrap());
    }
    for n in [1e-7,1e-5,1e-4,1e15,1e16,-1.75,0.0,-0.0,1.25e-18] {
        let mut f=parse("component App\n  state n = 0\n  view\n    text n\n").unwrap();
        f.components[0].states[0].expr=Expr::Number(n,f.components[0].span);
        test(&f)
    }
}

pub fn propagation(){
    let check=|file:&File,expanded:&Expanded| {
        let mut ps=vec![prop(PropertyKind::Always,PropertyForm::Expr(Expr::Bool(true,expanded.root.span)))];
        for name in ["n","m","last"]{
            for test in [PropertyTest::Whole,PropertyTest::In(vec![V::Number(1.),V::Number(2.)]),PropertyTest::Stays(V::Number(1.))] {
                ps.push(prop(PropertyKind::Always,PropertyForm::Hold{name:name.into(),test}));
            }
        }
        ps.push(prop(PropertyKind::Clock,PropertyForm::OnlyWrites(vec![])));
        probe(file,expanded,&ps);
    };
    for value in ["\"hi\"","1","missing","[]","[1, 2]","[\"x\"]"] {
        for expr in ["m.length","unknown(m)","unknown(m, m)","m.length + 1","min(m)","floor(m, m)","min(1,2)","m"] {
            let file=parse(&format!("component App\n  state n = 1\n  state m = {value}\n  derive last = {expr}\n  action go\n    n = {expr}\n  view\n    text n\n")).unwrap();
            check(&file,&expand(&file).unwrap());
        }
    }
    for event in ["for row in [1, 2] key=row\n      button \"go\" press=save(row)","button \"go\" press=save(1)","button \"go\" press=save","button \"go\" press=run"]{
        let file=parse(&format!("component App\n  state n = 1\n  state m = 2\n  derive last = n + m\n  action save(arg: number)\n    n = arg\n  action run\n    save(2)\n  view\n    {event}\n")).unwrap();
        let mut e=expand(&file).unwrap();
        check(&file,&e);
        e.root=file.components[0].clone();
        check(&file,&e);
    }
    let mut file=parse("component App\n  state n = 1\n  state m = 2\n  derive last = m\n  view\n    text n\n").unwrap();
    let at=file.components[0].span;
    for text in ["a\"b","\\","\r\n\t\0","\u{7f}\u{1}","\u{10ffff}\u{9ff}"]{
        file.components[0].states[0].expr=Expr::Str(text.to_string(),at);
        check(&file,&expand(&file).unwrap());
    }
    file.components[0].states[0].expr=Expr::Typed(Box::new(Expr::Number(1.,at)),TypeExpr::Named("number".into(),at),at);
    check(&file,&expand(&file).unwrap());
}

pub fn arm_cases() {
    let f=parse("component App\n  state x = 1\n  state n = 2\n  action go\n    n = 3\n  view\n    text n\n").unwrap();
    let mut e=expand(&f).unwrap();
    for owner in [Owner::Root,Owner::Arm{tag:2,arm:1}] {
        e.owners=vec![Owner::Root,owner];
        for allow in [vec![],vec!["n".into()]] {
            probe(&f,&e,&[prop(PropertyKind::After("go".into()),PropertyForm::OnlyWrites(allow))]);
        }
    }
}

pub fn quoted(text: &str) {
    let mut f = parse("component App\n  state mode = \"a\"\n  view\n    text mode\n").unwrap();
    let at = f.components[0].span;
    f.components[0].states[0].expr = Expr::Str(text.into(), at);
    let form = PropertyForm::Hold {
        name: "mode".into(),
        test: PropertyTest::In(vec![V::String("no".into())]),
    };
    probe(&f, &expand(&f).unwrap(), &[prop(PropertyKind::Always, form)]);
}

// The public API accepts independently assembled File and Expanded values.
// Command membership is a set over all send declarations.
pub fn module_commands() {
    use ModuleKind::{Event, Send, Source};
    let mut file = parse("component App\n  state n = 1\n  action go\n    n = 2\n  view\n    text n\n").unwrap();
    let mut expanded = expand(&file).unwrap();
    let span = expanded.root.span;
    expanded.root.actions[0].body.push(Stmt::Command {
        name: "nativeCall".into(), args: vec![], span,
    });
    let module = |name: &str, kind| ModuleDecl {
        name: name.into(), declared: name.into(), package: "test".into(),
        extension: "test".into(), kind, options: vec![], words: vec![],
        answers: None, args: vec![], raised: String::new(), hold: 0,
        budget: 0, handler: None, live: false, request: String::new(),
        sync: None, data_only: false, imported: false, view_only: false,
        substitute: String::new(), span,
    };
    let ps = [prop(PropertyKind::After("go".into()),
                   PropertyForm::OnlyWrites(vec!["n".into()]))];
    for kinds in [vec![Source], vec![Event], vec![Send], vec![Source, Send],
                  vec![Send, Source], vec![Event, Source], vec![Event, Source, Send]] {
        file.modules = vec![module("different", Send)];
        for &kind in &kinds { file.modules.push(module("nativeCall", kind)); }
        let checks = check_suggestions(&expanded, &file, &ps);
        assert_eq!(matches!(checks[0], SuggestionCheck::Keep), kinds.contains(&Send));
        probe(&file, &expanded, &ps);
    }
}

pub fn cycles() {
    let f=parse("component App\n  state n = true\n  action go\n    n = false\n  action next\n    n = true\n  view\n    text n\n").unwrap();
    let mut e=expand(&f).unwrap();
    let span=e.root.span;
    e.unexpanded.insert("kept".to_owned());
    let call=|name:&str| Stmt::Command{name:name.into(),args:vec![],span};
    let frame=|name:&str|prop(PropertyKind::After(name.into()),PropertyForm::OnlyWrites(vec![]));
    e.root.actions[0].body=vec![call("next")];
    e.root.actions[1].body=vec![call("go")];
    for (a,b) in [("go","next"),("next","go")] {
        probe(&f,&e,&[frame(a),frame(b),frame(a)]);
    }
    e.root.actions[1].body=vec![call("noSuch")];
    probe(&f,&e,&[frame("next"),frame("go")]);
    e.root.actions[1].body=vec![Stmt::Assign{target:"n".into(),expr:Expr::Bool(false,span),span}];
    e.root.actions[0].body=vec![call("next"),call("next")];
    probe(&f,&e,&[frame("go"),frame("next")]);
}

// Independent paths through a cached failure and a caller-supplied
// expansion. Compare the action declaration and its inlined copy.
pub fn witnesses() {
    let f=parse("component App\n  state n = true\n  mutation saved as shape string\n  action go\n    next()\n  action next\n    n = false\n  action third\n    send saved = keep(n)\n  view\n    text n\n").unwrap();
    let mut e=expand(&f).unwrap();
    let span=e.root.span;
    let frame=|name:&str|prop(PropertyKind::After(name.into()),PropertyForm::OnlyWrites(vec![]));
    let call=|name:&str|Stmt::Command{name:name.into(),args:vec![],span};
    let check=|e:&Expanded|probe(&f,e,&[frame("third"),frame("go"),frame("next")]);
    check(&e);
    e.root.mutations[0].then=Some(("missing".into(),span));
    check(&e);
    e.root.mutations[0].then=Some(("next".into(),span));
    e.root.mutations[0].mode=MutationMode::Queue;
    e.owners.clear();
    probe(&f,&e,&[prop(PropertyKind::Clock,PropertyForm::OnlyWrites(vec![]))]);
    check(&e);
    e.root.mutations.clear();
    check(&e);
    e.root.actions[1].body=vec![call("focus")];
    super::footprints::table(&f,&e);
    e.root.actions[0].body=vec![call("next")];
    e.root.actions[1].body=vec![call("go")];
    e.root.actions[2].body=vec![call("next")];
    probe(&f,&e,&[frame("go"),frame("third")]);
    e.root.actions[1].body=vec![Stmt::Assign{target:"unowned".into(),expr:Expr::Bool(true,span),span}];
    check(&e);
}
