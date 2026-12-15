// Additional comparisons for tests which exercise the engine, an
// inlined JS constant, or binding elision without entering a writer.
use crate::{derive, leaf_updates, plan::Plan, reference_derive, reference_leaf};

#[test]
fn cache_template() {
    assert_eq!(
        reference_derive::RUNTIME,
        derive::runtime(false, false).unwrap()
    );
    for a in [false, true] {
        for b in [false, true] {
            assert_eq!(reference_derive::runtime(a, b), derive::runtime(a, b));
        }
    }
}

#[test]
fn modal_plan() {
    let raw =
        contract::compile(include_str!("../tests/fixtures/modal-derive/app.contract")).unwrap();
    for development in [false, true] {
        let mut a = Plan::new(&raw);
        let mut b = Plan::new(&raw);
        a.facts.development = development;
        b.facts.development = development;
        assert_eq!(reference_derive::validation(&a), derive::validation(&b));
        assert_eq!(
            *a.facts.derive_functions.borrow(),
            *b.facts.derive_functions.borrow()
        );
    }
}

#[test]
fn passive_lists() {
    let source = include_str!("../../apps/web-fixture/saves/app.contract");
    for (from, to) in [
        ("text note.title", "text note.title"),
        ("text note.title", "text title"),
        (
            "text note.title",
            "button width=60 height=40 press=save aria-label=note.title",
        ),
        ("key=note.id", "key=currentId"),
    ] {
        let raw = contract::compile(&source.replacen(from, to, 1)).unwrap();
        for release in [false, true] {
            let mut a = Plan::new(&raw);
            let mut b = Plan::new(&raw);
            for plan in [&mut a, &mut b] {
                plan.facts.binding_graph.set(true);
                plan.facts.release_single_session = release;
            }
            assert_eq!(
                reference_leaf::flat_controls(&a),
                leaf_updates::flat_controls(&b)
            );
            assert_eq!(reference_leaf::slots(&a), leaf_updates::slots(&b));
            assert_eq!(reference_leaf::enabled(&a), leaf_updates::enabled(&b));
        }
    }
}
