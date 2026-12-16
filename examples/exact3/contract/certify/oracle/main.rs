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
// Rust's Certificate in the word order K publishes.
fn put_str(d: &mut Vec<u8>, s: &str) {
    blob(d, s.as_bytes());
}
fn put_pair(d: &mut Vec<u8>, (a, b): (i128, i128)) {
    d.extend(a.to_le_bytes());
    d.extend(b.to_le_bytes());
}
fn put_node(d: &mut Vec<u8>, n: &CertNode) {
    match n {
        CertNode::Farkas(w) => {
            word(d, 0);
            word(d, w.len());
            for (i, x) in w {
                d.extend((*i as u64).to_le_bytes());
                d.extend(x.to_le_bytes());
            }
        }
        CertNode::Equality(a, b) => {
            word(d, 1);
            put_str(d, a);
            put_str(d, b);
        }
        CertNode::BoolContradiction(a) => {
            word(d, 2);
            put_str(d, a);
        }
        CertNode::SafeArith(cs, inner) => {
            word(d, 3);
            word(d, cs.len());
            for c in cs {
                match c.op {
                    ArithOp::Add => word(d, 0),
                    ArithOp::Sub => word(d, 1),
                    ArithOp::MulConst(k) => {
                        word(d, 2);
                        d.extend(k.to_le_bytes());
                    }
                }
                put_str(d, &c.lhs_var);
                match &c.rhs_var {
                    Some(v) => {
                        word(d, 1);
                        put_str(d, v);
                    }
                    None => word(d, 0),
                }
                put_pair(d, c.lhs);
                put_pair(d, c.rhs);
                put_pair(d, c.out);
            }
            put_node(d, inner);
        }
        CertNode::CaseSplit(..) => unreachable!("certify emits no case split"),
        CertNode::FrameOnlyWrites { allowed, writes } => {
            word(d, 5);
            for xs in [allowed, writes] {
                word(d, xs.len());
                for x in xs {
                    put_str(d, x);
                }
            }
        }
    }
}
fn encode(c: &Certificate) -> Vec<u8> {
    let mut d = vec![];
    put_str(&mut d, &c.obligation);
    put_str(&mut d, &c.ir_digest);
    put_str(&mut d, &c.claim_digest);
    d.extend((c.step_limit as u64).to_le_bytes());
    word(&mut d, c.checker_version as usize);
    word(&mut d, c.domains.len());
    for v in &c.domains {
        put_str(&mut d, &v.name);
        word(&mut d, v.proven_finite as usize);
        word(&mut d, v.proven_integral as usize);
        match v.bounds {
            Some(b) => {
                word(&mut d, 1);
                put_pair(&mut d, b);
            }
            None => word(&mut d, 0),
        }
    }
    word(&mut d, c.base_ineqs.len());
    for iq in &c.base_ineqs {
        word(&mut d, iq.terms.len());
        for (v, k) in &iq.terms {
            put_str(&mut d, v);
            d.extend(k.to_le_bytes());
        }
        d.extend(iq.rhs.to_le_bytes());
    }
    word(&mut d, c.base_bools.len());
    for (v, b) in &c.base_bools {
        put_str(&mut d, v);
        word(&mut d, *b as usize);
    }
    for xs in [&c.base_eqs, &c.base_neqs] {
        word(&mut d, xs.len());
        for (a, b) in xs {
            put_str(&mut d, a);
            put_str(&mut d, b);
        }
    }
    put_node(&mut d, &c.root);
    d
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
                blob(&mut d, &encode(&c));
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
    if wrap_mode() {
        return;
    }
    boundary_cases();
    for param in ["capture_p", "p"] {
        case(&format!("component A\n  state x = 0\n  action go({param}: number)\n    x = 0\n  after \"go\" \"reflexive\"\n    expect {param} == {param}\n  view\n    text \"a\"\n"), 50000, false);
    }
    extra();
    nan_capture();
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
    json(&serde_json::to_vec(&bogus).unwrap());
    json_cases();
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
    generated_systems();
    name_cases();
    debug_cases();
    wrap_cases();
}

// Added after the kmutate pass on 91ed8193 and kept last so the numbers
// of earlier vectors stay put. The linear systems use the private solver
// and are defined after it; the public comparison drops that call.
fn generated_systems() {
    generated_linear();
    // record_safe names the written variable, not the first domain.
    case("component App:\n  state a: number = 0\n  state x: number = 0\n  always \"nonneg\":\n    expect x >= 0\n  action scale:\n    if x >= 0:\n      if x <= 100:\n        x = x + 1\n  view:\n    text `${x}`\n", 50000, false);
}

fn nan_capture() {
    // C-F2. A captured number parameter may be NaN. When its name is also a
    // state's pre-value symbol, `s != s` over it proves nothing.
    let src = "component A\n  state s = \"hey\"\n  state t = \"you\"\n  action go(pre_s: number)\n    s = s\n  after \"go\" \"nan\"\n    expect s == s\n  after \"go\" \"other\"\n    expect s == t\n  view\n    text \"a\"\n";
    let f = contract_syntax::parse(src).unwrap();
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    for caps in [std::collections::BTreeSet::new(), std::collections::BTreeSet::from(["pre_s".to_string()])] {
        for p in &c.properties {
            record(request(&e, c, p, &caps, 50000, 0), answer(certify_property(&f, &e, c, p, &caps)));
        }
    }
}
// Op 2 is serde_json::from_slice::<Certificate> followed by validate.
// A document serde refuses is the result word 0xFFFF_FFFE.
fn json(raw: &[u8]) {
    let mut t = Tape::new(2);
    t.raw = raw.to_vec();
    let d = match serde_json::from_slice::<Certificate>(raw) {
        Ok(c) => match validate(&c) {
            Ok(v) => [
                vec![0; 4],
                serde_json::to_vec(&(v.obligation, v.steps_checked)).unwrap(),
            ]
            .concat(),
            Err(e) => [vec![1, 0, 0, 0], e.0.into_bytes()].concat(),
        },
        Err(_) => u32::MAX.wrapping_sub(1).to_le_bytes().to_vec(),
    };
    record(t.finish(), d);
}
fn json_cases() {
    let src = "component A\n  state x = 0\n  action go\n    x = 1\n  always \"pos\"\n    expect x >= 0\n  view\n    text \"a\"\n";
    let f = contract_syntax::parse(src).unwrap();
    let e = contract_syntax::inline::expand(&f).unwrap();
    let c = &f.components[0];
    let CertVerdict::Checked { certificates, .. } =
        certify_property(&f, &e, c, &c.properties[0], &Default::default())
    else {
        unreachable!()
    };
    let good = serde_json::to_string(&certificates[0]).unwrap();
    json(good.as_bytes());
    json(format!(" {good}\n").as_bytes());
    json(format!("{good} x").as_bytes());
    json(good.replacen("\"root\"", "\"wire\":\"Certificate\",\"value\":0,\"rot\"", 1).as_bytes());
    json(good.replacen("{", "{\"extra\":[1,{\"a\":null}],", 1).as_bytes());
    json(good.replacen("\"checker_version\":1", "\"checker_version\":2", 1).as_bytes());
    json(good.replacen("\"checker_version\":1", "\"checker_version\":-1", 1).as_bytes());
    json(good.replacen("\"obligation\"", "\"obligation\":7,\"x\"", 1).as_bytes());
    for s in ["", "{", "[]", "null", "{}", "\"\\ud800\"", &"[".repeat(200), &good[..good.len() / 2]] {
        json(s.as_bytes());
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
    t.cells[78] = WRAP.load(std::sync::atomic::Ordering::Relaxed) as u32;
    // Debug overflow checks panic; the panic message is the result.
    let run = std::panic::catch_unwind(move || {
        let weights = reference::solve_farkas(&rows, &mut left);
        (weights, reference::infer_bounds(&rows, "x"), left)
    });
    let (weights, bounds, left) = match run {
        Ok(x) => x,
        Err(e) => {
            let mut d = u32::MAX.wrapping_sub(1).to_le_bytes().to_vec();
            blob(&mut d, e.downcast_ref::<&str>().map_or_else(|| e.downcast_ref::<String>().unwrap().clone(), |s| s.to_string()).as_bytes());
            return record(t.finish(), d);
        }
    };
    let mut d = vec![0; 4];
    d.extend((left as u64).to_le_bytes());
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
// Linear systems drawn as oracle/fuzz.rs
// draws them, from a fixed seed, so the mutation check reaches the
// solver's normalization and pivot arithmetic.
struct SystemRng(u64);
impl SystemRng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn big(&mut self) -> i128 {
        match self.below(8) {
            0 => 0,
            1 => self.below(7) as i128 - 3,
            2 => [i128::MAX, i128::MIN, i128::MAX - 1, i128::MIN + 1][self.below(4)],
            3 => (self.next() as i64) as i128,
            4 => (self.next() as i128) << 64 | self.next() as i128,
            5 => [9007199254740991, -9007199254740991, 1 << 62, 1 << 100][self.below(4)],
            _ => self.below(41) as i128 - 20,
        }
    }
}
fn generated_linear() {
    let mut r = SystemRng(0x9e37_79b9_7f4a_7c15);
    let vars = ["x", "y", "z", "b"];
    for _ in 0..200 {
        let rows: Vec<LinearIneq> = (0..r.below(7))
            .map(|_| LinearIneq {
                terms: (0..r.below(4)).map(|_| (vars[r.below(4)].to_string(), r.big())).collect(),
                rhs: r.big(),
            })
            .collect();
        let left = match r.below(4) {
            0 => r.below(20),
            1 => usize::MAX,
            _ => 50000,
        };
        linear(rows, left);
    }
    // Witness weights may reach 2^127 as u128: an index shared by both
    // rows of a combination, and a large multiplier on the negative row.
    let iq = |terms: &[(&str, i128)], rhs| LinearIneq {
        terms: terms.iter().map(|(s, c)| (s.to_string(), *c)).collect(),
        rhs,
    };
    linear(vec![iq(&[("x", 1)], -1), iq(&[("x", -(1 << 126)), ("y", -1)], 0), iq(&[("x", -(1 << 126)), ("y", 1)], 0)], 50000);
    linear(vec![iq(&[("x", -2)], 0), iq(&[("y", 42535295865117307932921825928971026432)], -3), iq(&[("y", -864691128455135232)], 2305843009213693952), iq(&[("x", 15), ("y", -1)], 0), iq(&[("x", 7), ("x", 1152921504606846977), ("x", 192)], 0)], 50000);
}
// Overflow checks follow the build. `harvest wrap`, built with the `wrap`
// profile (overflow-checks off), appends the linear systems again with
// request cell 78 set, where Rust wraps; the default build panics there.
static WRAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn wrap_mode() -> bool {
    if std::env::args().nth(1).as_deref() != Some("wrap") {
        return false;
    }
    let wraps = std::panic::catch_unwind(|| std::hint::black_box(i128::MAX) + std::hint::black_box(1)).is_ok();
    assert!(wraps, "`harvest wrap` needs a build without overflow checks");
    WRAP.store(true, std::sync::atomic::Ordering::Relaxed);
    extra();
    generated_linear();
    wrap_cases();
    true
}
// Each overflow site on both sides: a duplicate term whose sum overflows,
// pivots of i128::MIN against positive pivots with gcd 1, 2 and 2^126, and
// bound inference whose -rhs, - c, - 1 or -c overflows.
fn wrap_cases() {
    let iq = |terms: &[(&str, i128)], rhs| LinearIneq {
        terms: terms.iter().map(|(s, c)| (s.to_string(), *c)).collect(),
        rhs,
    };
    let min = i128::MIN;
    linear(vec![iq(&[("x", i128::MAX), ("x", 1)], 0)], 50000);
    linear(vec![iq(&[("x", i128::MAX), ("x", 1), ("x", 1)], -1), iq(&[("x", 1)], -1)], 50000);
    linear(vec![iq(&[("x", min + 1), ("x", -1)], 3), iq(&[("x", 2)], -4)], 50000);
    for cp in [1, 2, 6, 1 << 126, i128::MAX] {
        linear(vec![iq(&[("x", min)], 5), iq(&[("x", cp)], -2)], 50000);
        linear(vec![iq(&[("x", cp)], 1), iq(&[("x", min), ("y", 1)], -7), iq(&[("y", -1)], 0)], 50000);
    }
    for rhs in [min, min + 1, -1, 0, 1, i128::MAX] {
        for c in [min, min + 1, -2, -1] {
            linear(vec![iq(&[("x", c)], rhs)], 50000);
        }
    }
    linear(vec![iq(&[("x", -1)], min), iq(&[("x", min)], -3), iq(&[("x", 1)], 9)], 50000);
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
    // Debug overflow panics: a negative i128::MIN pivot, then infer_bounds
    // negating rhs, subtracting c and negating c, then the solver's merge.
    linear(vec![iq(&[("b", i128::MIN)], -8)], 50000);
    linear(vec![iq(&[("x", -1)], i128::MIN)], 50000);
    linear(vec![iq(&[("x", -2)], -i128::MAX)], 50000);
    linear(vec![iq(&[("x", -1)], i128::MIN), iq(&[("x", -2)], -i128::MAX)], 50000);
    linear(vec![iq(&[("x", -2)], -i128::MAX), iq(&[("x", -1)], i128::MIN)], 50000);
    linear(vec![iq(&[("y", 1)], 0), iq(&[("x", i128::MIN)], 5)], 50000);
    linear(vec![iq(&[("x", 1), ("x", i128::MAX)], 0)], 50000);
    linear(vec![iq(&[], -1), iq(&[("x", 1), ("x", i128::MAX)], 0)], 50000);
    linear(vec![iq(&[("x", -1)], i128::MIN)], 0);
    // The budget ends before the solver sorts the i128::MIN pivot.
    linear(vec![iq(&[("x", i128::MIN), ("z", 9)], 20), iq(&[("b", -3)], 7)], 1);
    linear(vec![iq(&[("x", i128::MIN), ("z", 9)], 20), iq(&[("b", -3)], 7)], 2);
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

// G1, added after the analyze re-vendoring and kept last. The vendored
// analyze keeps an empty name apart from a missing one and frames NUL in
// names. Parsed source has neither, but a caller can build both into the
// AST: a call chain's callee or caller, the After target, a written slot
// and an allowed list. A case whose expansion or certification fails in
// Rust is left out (stderr).
fn name_cases() {
    let source = "component A\n  state x = 0\n  state y = 0\n  action help\n    y = 1\n  action go\n    x = 1\n    help()\n  after \"go\" \"frame\"\n    only writes x\n  view\n    text \"a\"\n";
    for name in ["", "\0", "a\0", "help"] {
        for part in 0..4 {
            let mut f = contract_syntax::parse(source).unwrap();
            let c = &mut f.components[0];
            match part {
                0 => {
                    c.actions[0].name = name.into();
                    for s in &mut c.actions[1].body {
                        if let Stmt::Command { name: n, .. } = s {
                            *n = name.into();
                        }
                    }
                }
                1 => {
                    c.actions[1].name = name.into();
                    c.properties[0].kind = PropertyKind::After(name.into());
                }
                2 => {
                    c.states[1].name = name.into();
                    if let Stmt::Assign { target, .. } = &mut c.actions[0].body[0] {
                        *target = name.into();
                    }
                }
                _ => {
                    c.properties[0].lines[0].form =
                        PropertyForm::OnlyWrites(vec![name.into(), "x".into()]);
                }
            }
            let Ok(e) = contract_syntax::inline::expand(&f) else {
                eprintln!("name_cases {name:?} {part}: expansion fails");
                continue;
            };
            let c = &f.components[0];
            let p = &c.properties[0];
            let caps = Default::default();
            let run = std::panic::AssertUnwindSafe(|| certify_property(&f, &e, c, p, &caps));
            match std::panic::catch_unwind(run) {
                Ok(v) => record(request(&e, c, p, &caps, 50000, 0), answer(v)),
                Err(_) => eprintln!("name_cases {name:?} {part}: Rust panics"),
            }
        }
    }
    // A send cycle (the mutation's `then` is the sender, named NAME),
    // whose reason names the action and the chain in one framed text.
    for name in ["", "\0", "a\0", "help"] {
        let mut f = contract_syntax::parse(source).unwrap();
        let span = f.components[0].states[0].span;
        f.components[0].actions[1].name = name.into();
        f.components[0].properties[0].kind = PropertyKind::After(name.into());
        f.components[0].mutations.push(contract_syntax::MutationDecl {
            name: "reply".into(),
            shape: TypeExpr::Named("number".into(), span),
            mode: contract_syntax::MutationMode::Queue,
            refreshes: vec![],
            then: Some((name.into(), span)),
            span,
        });
        f.components[0].actions[1].body.push(Stmt::Send {
            target: "reply".into(),
            source: "source".into(),
            args: vec![],
            span,
        });
        let Ok(e) = contract_syntax::inline::expand(&f) else {
            eprintln!("name_cases {name:?} cycle: expansion fails");
            continue;
        };
        let c = &f.components[0];
        let p = &c.properties[0];
        let caps = Default::default();
        let run = std::panic::AssertUnwindSafe(|| certify_property(&f, &e, c, p, &caps));
        match std::panic::catch_unwind(run) {
            Ok(v) => record(request(&e, c, p, &caps, 50000, 0), answer(v)),
            Err(_) => eprintln!("name_cases {name:?} cycle: Rust panics"),
        }
    }
}

// The CacheKey hashes format!("{:?}") of the component and the property.
// Request op 5 renders that text alone, from the tape the adapter writes,
// so each vector compares K's text with Rust's byte for byte. Floats and
// strings sit on each side of every guard of cc_f64 and the escape table;
// seeded values (oracle/arb.rs) reach every variant and field.
include!("arb.inc");
fn debug_vector(kind: u32, tape: Vec<u8>, text: String) {
    let mut t = Tape::new(5);
    t.cells[65] = kind;
    t.raw = tape;
    record(t.finish(), text.into_bytes());
}
fn debug_component(c: &Component) {
    let mut tape = vec![];
    c.put(&mut tape);
    debug_vector(0, tape, format!("{c:?}"));
}
fn debug_property(p: &PropertyDecl) {
    let mut tape = vec![];
    p.put(&mut tape);
    debug_vector(1, tape, format!("{p:?}"));
}
fn debug_cases() {
    use contract_syntax::{PropertyLine, PropertyTest, PropertyValue, Span};
    for s in [include_str!("fixture0.txt"), include_str!("fixture2.txt")] {
        let f = contract_syntax::parse(s).unwrap();
        debug_component(&f.components[0]);
        debug_property(&f.components[0].properties[0]);
    }
    let span = Span::at(1, 2, 3, 4);
    let line = |test| PropertyLine {
        span,
        form: PropertyForm::Hold { name: "x".into(), test },
    };
    for chunk in arb_floats().chunks(6) {
        debug_property(&PropertyDecl {
            span,
            kind: PropertyKind::Always,
            name: "floats".into(),
            lines: chunk
                .iter()
                .map(|&x| line(PropertyTest::Equal(PropertyValue::Number(x))))
                .collect(),
        });
    }
    let mut texts: Vec<String> = ARB_TEXT.iter().map(|s| s.to_string()).collect();
    texts.push((0u8..128).map(char::from).collect());
    for chunk in texts.chunks(4) {
        debug_property(&PropertyDecl {
            span: Span::at(u32::MAX, 0, u32::MAX, 0),
            kind: PropertyKind::After(chunk[0].clone()),
            name: chunk.concat(),
            lines: vec![PropertyLine {
                span,
                form: PropertyForm::OnlyWrites(chunk.to_vec()),
            }],
        });
    }
    for seed in 0..24 {
        debug_property(&PropertyDecl::arb(&mut ArbRng::new(seed, 4), 0));
        debug_component(&Component::arb(&mut ArbRng::new(seed, 2), 0));
    }
}
