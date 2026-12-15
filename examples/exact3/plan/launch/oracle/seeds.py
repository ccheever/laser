"""Record each derivation the launch_set test makes through a seeded lookup.

The stock capture records Set::derive. The law test also derives through
Unindexed lookups, whose sets only feed the cost law. This records those
sets too, with the seed's three flags as the observation mask (bit 0 scans
the sources, bit 1 reads headers early, bit 2 scans the theme).

EXTRA is one case the lead added, not a stock test: plans that reach the
1,024-instruction bound without nodes, declare their own Accept and
Content-Type headers, or ask one source through two fetches. Rust derives
each; the stock tests reach none of these edges.
"""
from pathlib import Path


EXTRA = 'lead_bounds_headers_and_first_fetch'

CASE = r'''
fn lead_plan(method: &str, headers: &[(&str, &str)], body: &str, document: &str, twice: bool, jumps: usize) -> Plan {
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let unit = b.constant(&Value::Unit);
    let router = b.record("Router", &[("tab", string)]);
    let nav = b.slot("nav", router, unit);
    b.set_router(nav);
    b.route("home", "/", None, false, false);
    let home = b.str("home");
    let mut a = Asm::new();
    a.load_slot(nav).call(Stdlib::Top).field(1).str(home);
    a.simple(Opcode::Eq);
    for _ in 0..jumps {
        let next = a.label();
        a.jump(next).place(next);
    }
    let gate = b.code(a);
    let origin = "https://x.example";
    let source = b.source("s", &vec![string; 0], string);
    b.fetch(source, method, origin, origin, &[], headers, body, document, "");
    if twice {
        b.fetch(source, "GET", "https://y.example", "https://y.example", &[], &[], "", "", "");
    }
    let r = b.resource("r", "s", &[], string, None);
    b.set_resource_gate(r, gate);
    b.finish().unwrap()
}

fn lead_bounds_headers_and_first_fetch() {
    for jumps in 1008..1026 {
        capture::launch(&lead_plan("GET", &[], "", "", false, jumps));
    }
    capture::launch(&lead_plan("GET", &[("ACCEPT", "text/html"), ("X-Mode", "plain")], "", "", false, 0));
    capture::launch(&lead_plan("POST", &[("accept", "*/*"), ("Content-type", "application/graphql")], "graphql", "query { notes { id } }", false, 0));
    capture::launch(&lead_plan("POST", &[], "graphql", "{ notes }", false, 0));
    capture::launch(&lead_plan("GET", &[], "", "", true, 0));
}
'''


def instrument(group, text, capture):
    assert group == 'launch_set'
    old = 'move |plan| Set::derive_by(plan, |reads| Unindexed(Index::new(reads), seed))'
    assert text.count(old) == 1
    text = text.replace(old, 'move |plan| { let set = Set::derive_by(plan, |reads| '
                        'Unindexed(Index::new(reads), seed)); capture::record_seeded(plan, &set, seed); set }')
    text += CASE
    code = Path(__file__).with_name('seeds.rs').read_text()
    return text, capture.rstrip()[:-1]+code+'}\n'
