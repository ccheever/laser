// The original test module resolves contract::tests through this capture
// point. Every successful parse becomes a writer input, including the cases
// that assert only on the syntax. Rejections are logged separately.
extern crate self as contract;
use contract_syntax::*;
use exact_plan::{ComponentUsesId, NodesId, Plan, Value};
pub use reference::SourceMap;
use std::io::Write;
mod resolved_use;
mod tests_json;
use tests_json::store::Store;
mod cases;
mod extra;
mod generated;
mod probes;
mod reviewed;
mod timing;
mod writers;

fn record(name: &str, line: String) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(name)
        .unwrap();
    writeln!(f, "{line}").unwrap();
}
fn tests(src: &str) -> Result<Vec<TestDecl>, reference::CompileError> {
    let r = reference::tests(src);
    match &r {
        Ok(t) => {
            json(t, &[]);
            record("inputs.tsv", format!("{src:?}\tok"))
        }
        Err(e) => record("inputs.tsv", format!("{src:?}\t{}\t{:?}", e.id, e.message)),
    }
    r
}
fn tests_json(t: &[TestDecl]) -> String {
    writers::check(t, None)
}
fn json(t: &[TestDecl], a: &[PropertyDecl]) {
    let mut s = Store::default();
    let x = s.list(t);
    let y = s.list(a);
    let want = tests_json(t);
    let full = writers::check(t, Some(a));
    record(
        "json.tsv",
        format!(
            "{x}\t{y}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}",
            s.bytes, s.edges, s.rows, s.cells, want, full
        ),
    );
}
fn mount(plan: &Plan) {
    let rust = reference::resolved_use::UseViews::new(plan);
    let k = resolved_use::UseViews::new(plan);
    let mut words = vec![];
    let mut values = vec![];
    let mut actual = k.nodes();
    for node in rust.nodes() {
        let n = actual.next().expect("missing mounted node");
        let start = words.len();
        words.extend([
            node.node.0,
            node.use_id.map_or(u32::MAX, |id| id.0),
            node.arms().len() as u32,
        ]);
        for a in node.arms() {
            words.extend([a.id.0, a.use_id.map_or(u32::MAX, |id| id.0)])
        }
        assert_eq!(n.raw, &words[start..]);
        assert_eq!(n.test_id(), node.test_id());
        assert_eq!(
            n.id_binding().map(|b| b.expr),
            node.id_binding().map(|b| b.expr)
        );
        assert_eq!(
            n.bindings().map(|b| b.expr).collect::<Vec<_>>(),
            node.bindings().map(|b| b.expr).collect::<Vec<_>>()
        );
        for i in 0..=plan.derives.len() as u32 {
            assert_eq!(n.argument(i), node.argument(i));
        }
        let mut regions = vec![None];
        for a in node.arms() {
            regions.push(Some(plan.arm(a.id).region.0))
        }
        for d in plan.component_defs.iter() {
            regions.push(Some(plan.arm(d.arm).region.0))
        }
        let rf: Vec<_> = regions
            .iter()
            .map(|&region| reference::resolved_use::Frame {
                region,
                ..Default::default()
            })
            .collect();
        let kf: Vec<_> = regions
            .iter()
            .map(|&region| resolved_use::Frame {
                region,
                ..Default::default()
            })
            .collect();
        assert_eq!(
            n.caller_frames(&kf).map(|s| s.len()),
            node.caller_frames(&rf).map(|s| s.len())
        );
        let mut check = |code: Option<exact_plan::Code>, v: Option<Value>| {
            let b = v.map_or_else(Vec::new, |x| x.to_bytes());
            values.extend([
                start as u32,
                code.map_or(u32::MAX, |c| c.offset),
                code.map_or(0, |c| c.len),
                b.len() as u32,
            ]);
            values.extend(b.into_iter().map(u32::from));
        };
        check(None, node.test_id().map(Value::from));
        for b in node.bindings() {
            let c = b.expr;
            let v = node.literal_value(c);
            assert_eq!(
                n.literal_value(c),
                v,
                "node {:?} code {:?}",
                n.raw,
                plan.code(c)
            );
            assert_eq!(n.argument_alias(c), node.argument_alias(c));
            for a in node.arms() {
                assert_eq!(
                    n.argument_alias_in(c, Some(a.id)),
                    node.argument_alias_in(c, Some(a.id))
                );
            }
            check(Some(c), v);
        }
    }
    assert!(actual.next().is_none());
    for i in 0..=plan.nodes.len() as u32 {
        for j in 0..=plan.component_uses.len() as u32 + 1 {
            let id = (j > 0).then(|| ComponentUsesId(j - 1));
            let a = rust.resolve(NodesId(i), id);
            let b = k.resolve(NodesId(i), id);
            assert_eq!(a.is_some(), b.is_some());
            if let (Some(a), Some(b)) = (a, b) {
                assert_eq!(
                    a.arms()
                        .iter()
                        .map(|v| (v.id, v.use_id))
                        .collect::<Vec<_>>(),
                    b.arms()
                        .iter()
                        .map(|v| (v.id, v.use_id))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
    record(
        "plans.tsv",
        format!("{:?}\t{:?}\t{words:?}\t{values:?}", k.words, k.bytes),
    );
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("mounts") {
        return generated::mounts();
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    if std::env::args().nth(1).as_deref() == Some("bench") {
        timing::prepared();
        return timing::run();
    }
    for f in ["inputs.tsv", "json.tsv", "plans.tsv", "aliases.tsv"] {
        std::fs::write(f, "").unwrap()
    }
    cases::run();
    extra::cases();
    probes::cases();
    probes::sites();
    probes::limits();
    for (_, src) in reviewed::PROGRAMS
        .iter()
        .chain([("badge", include_str!("badge.contract"))].iter())
    {
        for tier in [
            reference::ComponentTier::Inline,
            reference::ComponentTier::Defs,
            reference::ComponentTier::Frames,
        ] {
            if let Ok(mut p) = reference::compile_at_tier(src, tier) {
                mount(&p);
                if *src == include_str!("badge.contract") && p.component_uses.len() == 2 {
                    p.component_uses[1].args = p.component_uses[0].args;
                    mount(&p)
                }
            }
        }
    }
    let (tests, authored) = writers::counts();
    println!("direct tests_json {tests} authored_json {authored}");
}
