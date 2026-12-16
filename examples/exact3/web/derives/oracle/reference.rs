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

// Compare the adapter with the unmodified Rust token matcher across
// a real piece boundary, including a split multibyte character.
#[test]
fn long_field() {
    let pad = " ".repeat(1024 * 1024 - 2);
    for tail in ["CC-1", "Off", "transaction-currency", "𝄞 cc-", "CC", "a\u{b}off"] {
        let text = format!("{pad}{tail}");
        for sensitive in [true,false] {
            assert_eq!(crate::visit_writes::autofill(&text, sensitive), autofill(&text, sensitive));
        }
    }
}

// Exercised by the projection harness even when no assigned fixture
// needs dynamic route validation or an address exclusion mask.
#[test]
fn projection_edges() {
    use crate::derives_k::*;
    let mut slots = [0; 2];
    assert_eq!(web_derives_writes(&[34, 1], &[], 1, &mut slots).unwrap(), 1);
    assert_eq!(slots,[0,1]);
    assert!(web_derives_disjoint(4, &[1, 2], &[0, 3, 4]).unwrap());
    assert!(web_derives_bounded(1, &[0, 1f64.to_bits(), 0], &[]).unwrap());
    let mut indices = [u32::MAX; 2];
    assert_eq!(web_derives_excluded_indices(&[0,1],&slots,&mut indices).unwrap(),1);
    assert_eq!(indices[0],1);
}
