use contract_certify::{certify_property, requires_discharged, CertVerdict, CertifySession};
use contract_certify_validator::{
    validate, ArithOp, CertNode, Certificate, SafeArithCheck, VarDomain, SAFE_INT_MAX,
};
include!("project.inc");
fn word(d: &mut Vec<u8>, n: usize) {
    d.extend((n as u32).to_le_bytes());
}
fn blob(d: &mut Vec<u8>, s: &[u8]) {
    word(d, s.len());
    d.extend(s);
}
fn record(t: Vec<u8>, d: Vec<u8>) {
    for b in t {
        print!("{b:02x}");
    }
    print!(" ");
    for b in d {
        print!("{b:02x}");
    }
    println!();
}
fn answer(v: CertVerdict) -> Vec<u8> {
    let mut d = vec![];
    match v {
        CertVerdict::Checked {
            certificates,
            vc_nodes_visited,
            steps_used,
            cached,
        } => {
            word(&mut d, if cached { 2 } else { 0 });
            word(&mut d, vc_nodes_visited);
            d.extend((steps_used as u64).to_le_bytes());
            for c in certificates {
                blob(&mut d, &serde_json::to_vec(&c).unwrap());
            }
        }
        CertVerdict::Unknown {
            reason,
            vc_nodes_visited,
            steps_used,
        } => {
            word(&mut d, 1);
            word(&mut d, vc_nodes_visited);
            d.extend((steps_used as u64).to_le_bytes());
            blob(&mut d, reason.as_bytes());
        }
    }
    d
}
fn case(src: &str, limit: usize, cached: bool) {
    let f = contract_syntax::parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    for a in &c.actions {
        if !a.requires.is_empty() {
            record(
                requirement(c, a),
                (requires_discharged(c, a) as u32).to_le_bytes().to_vec(),
            );
        }
    }
    let caps = Default::default();
    for p in &c.properties {
        let mut session = CertifySession::with_step_limit(limit);
        let v = session.certify_component_property(&f, &e, c, p, &caps);
        if limit == 50000 {
            assert_eq!(v, certify_property(&f, &e, c, p, &caps));
        }
        record(request(&e, c, p, &caps, limit, 0), answer(v));
        if cached {
            record(
                request(&e, c, p, &caps, limit, 3),
                answer(session.certify_component_property(&f, &e, c, p, &caps)),
            );
        }
    }
}
fn boundary_cases() {
    let source = "component A\n  state x = 0\n  derive z = x\n  action help\n    x = 1\n  action go\n    help()\n  always \"check\"\n    expect x >= 0\n  view\n    text \"a\"\n";
    let mut f = contract_syntax::parse(source).unwrap();
    let span = f.components[0].states[0].span;
    f.components[0].persist.push(contract_syntax::Persist {
        name: "x".into(),
        span,
    });
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    let send = |p: &PropertyDecl| {
        let caps = Default::default();
        record(
            request(&e, c, p, &caps, 50000, 0),
            answer(certify_property(&f, &e, c, p, &caps)),
        );
    };
    let mut p = c.properties[0].clone();
    send(&p);
    p.lines[0].form = PropertyForm::Expr(Expr::Ident("z".into(), span));
    send(&p);
    p.lines[0].form = PropertyForm::Expr(Expr::Match {
        subject: Box::new(Expr::None(span)),
        var: "x".into(),
        some: Box::new(Expr::Ident("x".into(), span)),
        none: Box::new(Expr::Bool(false, span)),
        span,
    });
    send(&p);
    for name in [
        "cos", "tan", "asin", "acos", "atan", "atan2", "sqrt", "pow", "exp", "log", "log10",
        "floor", "ceil", "round", "sum", "map", "filter", "every", "reduce", "flatMap", "other",
    ] {
        p.lines[0].form = PropertyForm::Expr(Expr::Call(name.into(), vec![], span));
        send(&p);
    }
    for kind in [
        PropertyKind::After("nowhere".into()),
        PropertyKind::Clock,
        PropertyKind::NeverRefuses,
        PropertyKind::Always,
        PropertyKind::After("go".into()),
    ] {
        p.kind = kind;
        for allowed in [vec![], vec!["x".into()], vec!["z".into(), "x".into()]] {
            p.lines[0].form = PropertyForm::OnlyWrites(allowed);
            send(&p);
        }
    }
    for pred in ["a == b", "a == a", "a != a", "a == true", "a != b"] {
        case(&format!("component A\n  state a = true\n  state b = true\n  action go\n    a = b\n  always \"check\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    for pred in ["x == x", "x != x", "x == y", "x == \"a\"", "x != \"b\""] {
        case(&format!("component A\n  state x = \"a\"\n  state y = \"a\"\n  action go\n    x = y\n  always \"check\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    for pred in ["-x", "old()", "unknown(x)", "none", "x == 0 && !(x > 0)"] {
        case(&format!("component A\n  state x = 0\n  action go\n    x = x\n  after \"go\" \"check\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
}
fn path_cases() {
    case("component A\n  state x = 0\n  action help\n    requires x < 10\n    x = x\n  action go\n    if x < 10\n      help()\n  after \"help\" \"guard\"\n    expect x < 10\n  view\n    text \"a\"\n",50000,false);
    let source = "component A\n  state x = 0\n  action go\n    x = x\n  after \"go\" \"answer\"\n    expect x >= 0\n  view\n    text \"a\"\n";
    let mut f = contract_syntax::parse(source).unwrap();
    let span = f.components[0].states[0].span;
    f.components[0]
        .mutations
        .push(contract_syntax::MutationDecl {
            name: "reply".into(),
            shape: TypeExpr::Named("number".into(), span),
            mode: contract_syntax::MutationMode::Queue,
            refreshes: vec![],
            then: Some(("go".into(), span)),
            span,
        });
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    let mut p = c.properties[0].clone();
    let caps = Default::default();
    let send = |c: &Component, p: &PropertyDecl| {
        record(
            request(&e, c, p, &caps, 50000, 0),
            answer(certify_property(&f, &e, c, p, &caps)),
        );
    };
    for stmt in [
        Stmt::Send {
            target: "x".into(),
            source: "source".into(),
            args: vec![],
            span,
        },
        Stmt::Match {
            subject: Expr::None(span),
            some: ("a".into(), vec![]),
            none: vec![],
            span,
        },
        Stmt::MatchArms {
            subject: Expr::None(span),
            outcome: None,
            arms: vec![],
            span,
        },
        Stmt::If {
            cond: Expr::None(span),
            then: vec![],
            otherwise: vec![],
            span,
        },
    ] {
        let mut changed = c.clone();
        changed.actions[0].body = vec![stmt];
        send(&changed, &p);
    }
    p.kind = PropertyKind::Always;
    p.lines[0].form = PropertyForm::Expr(Expr::Ident("reply".into(), span));
    send(c, &p);
    p.kind = PropertyKind::Clock;
    p.lines[0].form = PropertyForm::OnlyWrites(vec!["x".into()]);
    send(c, &p);
    for pred in ["x == y", "x == y && y == x", "x == y && y == z", "x == z"] {
        case(&format!("component A\n  state x = \"s\"\n  state y = \"s\"\n  state z = \"s\"\n  action go\n    z = x\n  always \"chain\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    for body in [
        "if x >= 10\n      x = x\n    else\n      help()",
        "if x < 10\n      help()",
    ] {
        let src=format!("component A\n  state x = 0\n  action help\n    requires x < 10\n    x = 2\n  action go\n    {body}\n  view\n    text \"a\"\n");
        case(&src, 50000, false);
        let mut f = contract_syntax::parse(&src).unwrap();
        let c = &mut f.components[0];
        c.tools.push(contract_syntax::tool::Tool {
            name: "external".into(),
            consequence: contract_syntax::tool::Consequence::Writes,
            additive: false,
            idempotent: false,
            closed: false,
            description: String::new(),
            action: ("help".into(), span),
            returns: None,
            fails: None,
            available: None,
            span,
        });
        let a = &c.actions[0];
        record(
            requirement(c, a),
            (requires_discharged(c, a) as u32).to_le_bytes().to_vec(),
        );
    }
    for pred in [
        "9007199254740991 + 0 >= 0",
        "9007199254740991 + 1 >= 0",
        "1 + 9007199254740991 >= 0",
        "0 - 1 < 0",
    ] {
        case(&format!("component A\n  state x = 0\n  always \"safe\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
}
fn main() {
    boundary_cases();
    for param in ["capture_p", "p"] {
        case(&format!("component A\n  state x = 0\n  action go({param}: number)\n    x = 0\n  after \"go\" \"reflexive\"\n    expect {param} == {param}\n  view\n    text \"a\"\n"), 50000, false);
    }
    extra();
    path_cases();
    for s in [
        include_str!("fixture0.txt"),
        include_str!("fixture1.txt"),
        include_str!("fixture2.txt"),
    ] {
        case(s, 50000, true);
    }
    // Two distinct symbolic columns make the two equality directions observable.
    case("component A\n  state x = 0\n  state y = 0\n  action go\n    x = x\n  always \"equal\"\n    expect x == y\n  view\n    text \"a\"\n",50000,false);
    let bogus: Certificate = include!("bogus.inc");
    let mut t = Tape::new(2);
    t.raw = serde_json::to_vec(&bogus).unwrap();
    record(t.finish(), validate(&bogus).unwrap_err().0.into_bytes());
    for limit in [0, 1, 2, 3, 4, 5, 6, 9, 10, usize::MAX] {
        case(include_str!("fixture2.txt"), limit, false);
    }
    for pred in [
        "true",
        "false",
        "x >= 0",
        "x == 0",
        "x == 1",
        "x == -1",
        "x != 1",
        "x >= 1",
        "x <= 2 && x >= 0",
        "x * x >= 0",
        "x / 2 >= 0",
        "sin(x) <= 1",
        "x >= 0.5",
        "x < 9007199254740992",
        "x == x",
        "x",
        "!(x == 2)",
        "x > 1 || x <= 1",
        "true == false",
        "x == true",
        "1 + 1 == 2",
        "x + 1 >= 0",
        "1 - x <= 1",
        "x * -2 <= 0",
        "!\"x\"",
        "x <= 2 % 1",
    ] {
        case(&format!("component A\n  state x = 0\n  always \"check\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    let mut seed = 739u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        case(&format!("component A\n  state x = {}\n  always \"bound\"\n    expect x >= {}\n  view\n    text \"a\"\n",seed%12,(seed>>5)%12),50000,false);
    }
    for body in ["if x < 10\n      help()", "help()"] {
        case(&format!("component A\n  state x = 0\n  action help\n    requires x < 10\n    x = 2\n  action go\n    {body}\n  view\n    text \"a\"\n"),50000,false);
    }
    for pred in [
        "old(x) == x",
        "old(y) >= 1",
        "old(1) >= 1",
        "x == old(x)",
        "x >= 0",
        "old(x) < x",
        "x != old(x)",
    ] {
        case(&format!("component A\n  state x = 0\n  action go\n    x = x\n  after \"go\" \"identity\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    for pred in ["b", "!b", "b == true", "b != false"] {
        case(&format!("component A\n  state b = true\n  action go\n    b = b\n  always \"bool\"\n    expect {pred}\n  view\n    text \"a\"\n"),50000,false);
    }
    for allowed in ["only writes x", "writes none"] {
        case(&format!("component A\n  state x = 0\n  action go\n    x = 1\n  after \"go\" \"frame\"\n    {allowed}\n  view\n    text \"a\"\n"),50000,false);
    }
}

#[path = "../src/farkas.rs"]
mod reference;
use contract_certify_validator::LinearIneq;
fn wide(t: &mut Tape, n: i128) -> u32 {
    t.row(&[
        n as u32,
        (n >> 32) as u32,
        (n >> 64) as u32,
        (n >> 96) as u32,
    ])
}
fn linear(rows: Vec<LinearIneq>, mut left: usize) {
    let mut t = Tape::new(4);
    let mut ids = vec![];
    for iq in &rows {
        let mut terms = vec![];
        for (v, c) in &iq.terms {
            let pair = [t.text(v), wide(&mut t, *c)];
            terms.push(t.row(&pair));
        }
        let row = [t.list(terms), wide(&mut t, iq.rhs)];
        ids.push(t.row(&row));
    }
    t.cells[65] = t.list(ids);
    t.cells[66] = t.text("x");
    t.cells[73] = left as u32;
    t.cells[74] = ((left as u64) >> 32) as u32;
    let weights = reference::solve_farkas(&rows, &mut left);
    let bounds = reference::infer_bounds(&rows, "x");
    let mut d = (left as u64).to_le_bytes().to_vec();
    for b in [bounds.0, bounds.1] {
        word(&mut d, b.is_some() as usize);
        if let Some(x) = b {
            d.extend(x.to_le_bytes());
        }
    }
    for (i, w) in weights.unwrap_or_default() {
        word(&mut d, i);
        d.extend(w.to_le_bytes());
    }
    record(t.finish(), d);
}
fn extra() {
    let iq = |terms: &[(&str, i128)], rhs| LinearIneq {
        terms: terms.iter().map(|(s, c)| (s.to_string(), *c)).collect(),
        rhs,
    };
    linear(vec![], 0);
    linear(vec![iq(&[("x", 0), ("y", 1), ("y", -1)], -1)], 1);
    linear(vec![iq(&[("x", 2)], -1), iq(&[("x", 3)], -7)], 2);
    linear(vec![iq(&[("x", -3)], -8), iq(&[("x", -2)], 3)], 2);
    for left in [0, 1, 2, 3, usize::MAX] {
        linear(vec![iq(&[("x", 6)], -7), iq(&[("x", -9)], 8)], left);
    }
    linear(
        vec![
            iq(&[("x", 1)], i128::MAX),
            iq(&[("x", -2)], 0),
            iq(&[("x", 1)], -2),
        ],
        5,
    );
    linear(
        vec![iq(&[("x", 1 << 88)], -9), iq(&[("x", -(1 << 83))], 0)],
        3,
    );
    linear(
        vec![
            iq(&[("y", 2), ("x", 2)], -1),
            iq(&[("x", -1)], 0),
            iq(&[("y", -1)], 0),
        ],
        9,
    );
    for count in [127, 128] {
        let mut rows = vec![iq(&[("z", 1)], 0); count - 1];
        rows.extend([
            iq(&[("y", -1)], 0),
            iq(&[("x", 1), ("y", 1)], -1),
            iq(&[("x", -1)], 0),
        ]);
        linear(rows, 500);
    }
    // C-F1. The contradiction wins before the fourth row could overflow.
    let rows = vec![
        iq(&[], -3442777278012568522),
        iq(&[("b",7162592347070781278),("c",-104793604654334220884991967252180993004)],-55),
        iq(&[("a",-1)],1),
        iq(&[("c",0),("b",i128::MAX),("b",i128::MAX)],-1),
        iq(&[("b",1),("x",4)],-1),
        iq(&[],10),
    ];
    linear(rows.clone(),51);
    linear(rows,0);
    linear(vec![iq(&[],0),iq(&[("x",1),("x",-1)],-1),iq(&[("b",i128::MAX),("b",1)],3),iq(&[("x",1)],5)],2);
    linear(vec![iq(&[], -1)],1usize<<32);
    for op in [
        "x + 1",
        "x - 1",
        "x * 0",
        "x * -2",
        "1 + x",
        "x + x",
        "x * 9007199254740991",
    ] {
        case(
            &include_str!("fixture2.txt").replace("3 * x", op),
            50000,
            false,
        );
    }
    for param in ["p: number", "capture_p: number", "p: bool", "p: string"] {
        let name = param.split(':').next().unwrap();
        case(&format!("component A\n  state x = 0\n  action go({param})\n    x = {name}\n  after \"go\" \"typed\"\n    expect x >= 0\n  view\n    text \"a\"\n"),50000,false);
    }
    case("component A\n  state s = \"hey\"\n  action go\n    s = s\n  after \"go\" \"symbol\"\n    expect s == old(s)\n  view\n    text \"a\"\n",50000,false);
    case("component A\n  state x = 0\n  action help\n    requires x < 10\n    x = 2\n  action go\n    if x < 10\n      help()\n  view\n    button press=help\n      text \"a\"\n",50000,false);
    case(
        &include_str!("fixture0.txt")
            .replace("n >= 10 && n <= 100", "n >= 10")
            .replace("    requires n <= 100", ""),
        50000,
        false,
    );
    let f = contract_syntax::parse(include_str!("fixture2.txt")).unwrap();
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    for kind in [
        PropertyKind::After("nowhere".to_string()),
        PropertyKind::NeverRefuses,
        PropertyKind::Clock,
    ] {
        let mut p = c.properties[0].clone();
        p.kind = kind;
        let caps = Default::default();
        record(
            request(&e, c, &p, &caps, 50000, 0),
            answer(certify_property(&f, &e, c, &p, &caps)),
        );
    }
}
