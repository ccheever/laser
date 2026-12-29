// What it costs Exact3 today to take a list of objects out of JavaScript: a call that gives the list, against one that builds the same
// list and gives only its length. Rounds are interleaved, and the median of the differences counts.
use exact_js_api::{CallSignature, EngineConfig, JsEngine};
use exact_js_ibex::IbexEngine;
use exact_js_ibex_compile::compile_module;
use exact_js_value::{RecordFields, Shape};
use std::time::Instant;
const SRC: &str = r#"
function small(n) { const out = []; for (let i = 0; i < n; i++) out.push({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 }); return out; }
function message(n) { const out = []; for (let i = 0; i < n; i++) out.push({ id: "m" + i, channel: "team/project-" + (i % 40), author: "user" + (i % 91), body: "Shall we look at this again on Thursday, number " + i, time: 1700000000 + i, edited: i % 9 === 0, unread: i % 4 === 0, likes: i % 5 }); return out; }
NAMES
"#;
fn main() {
    let sizes = [0usize, 50, 2000, 20000];
    let mut names = String::new();
    for n in sizes { for k in ["small", "message"] { names += &format!("export function {k}{n}() {{ return {k}({n}); }}\nexport function {k}{n}_len() {{ return {k}({n}).length; }}\n"); } }
    let module = compile_module("rows.js", &SRC.replace("NAMES", &names)).unwrap();
    let mut engine = IbexEngine::new(EngineConfig { runaway_timeout_ms: 0, ..EngineConfig::default() }).unwrap();
    let rec = |f: &[(&str, Shape)]| Shape::Record(RecordFields::new(f.iter().map(|(n, s)| (n.to_string(), s.clone())).collect::<Vec<_>>()));
    let small = rec(&[("id", Shape::Number), ("price", Shape::Number), ("qty", Shape::Number), ("active", Shape::Bool)]);
    let message = rec(&[("id", Shape::String), ("channel", Shape::String), ("author", Shape::String), ("body", Shape::String), ("time", Shape::Number), ("edited", Shape::Bool), ("unread", Shape::Bool), ("likes", Shape::Number)]);
    for (k, shape) in [("small", small), ("message", message)] { for n in sizes {
        let whole = CallSignature { args: vec![], result: Some(Shape::list(shape.clone())) };
        let len = CallSignature { args: vec![], result: Some(Shape::Number) };
        let (mut diff, mut all, mut bytes) = (vec![], vec![], 0);
        for _ in 0..(400_000 / (n + 200)).clamp(21, 401) {
            let t = Instant::now(); let a = engine.call_stateless(&module, &format!("{k}{n}"), &[], Some(&whole)).unwrap(); let t1 = t.elapsed().as_secs_f64() * 1e6;
            let t = Instant::now(); engine.call_stateless(&module, &format!("{k}{n}_len"), &[], Some(&len)).unwrap(); let t2 = t.elapsed().as_secs_f64() * 1e6;
            bytes = a.value_bytes.len(); diff.push(t1 - t2); all.push(t1);
        }
        diff.sort_by(f64::total_cmp); all.sort_by(f64::total_cmp);
        let q = |v: &Vec<f64>, p: usize| v[v.len() * p / 4];
        println!("{k:8} {n:6} rows, {bytes:8} bytes: the way out takes {:8.1} us [{:.1}, {:.1}], {:6.0} ns for each. The whole call {:9.1} us", q(&diff, 2), q(&diff, 1), q(&diff, 3), q(&diff, 2) * 1000.0 / n.max(1) as f64, q(&all, 2));
    } }
}
