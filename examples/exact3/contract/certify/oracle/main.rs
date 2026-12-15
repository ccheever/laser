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
fn main() {
    for s in [
        include_str!("fixture0.txt"),
        include_str!("fixture1.txt"),
        include_str!("fixture2.txt"),
    ] {
        case(s, 50000, true);
    }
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
