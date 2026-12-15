// Exercise the two public wrappers that the original Cargo tests reach
// only through other entries. Use the unchanged termination test fixtures.
use contract_lower::{Bound, Site, termination::Check};
use exact_plan::ActionsId;

#[test]
fn render_switch_and_admission() {
    for (source, steps, admitted) in [
        (
            include_str!("../../cli/tests/fixtures/termination/literal-over-bound.contract"),
            132_612,
            false,
        ),
        (
            include_str!("../../../diag/fixtures/lower-termination-bound/within/app.contract"),
            12,
            true,
        ),
    ] {
        let file = contract_syntax::parse(source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let plan = contract_lower::lower(&checked, &analysis, None).unwrap();
        for render in [false, true] {
            let check = Check::with_render_bindings(&plan, render);
            let row = check
                .bounds()
                .iter()
                .find(|row| row.site == Site::Action(ActionsId(0)))
                .unwrap();
            assert_eq!(row.steps, Bound::AtMost(steps));
            assert_eq!(row.holds_for_all_admitted_values(), admitted);
        }
    }
}

// The same constructors feed the unmodified Rust driver. Its serialized
// results are checked against plans.gz before this integration test runs.
#[path = "term_adapter_surface/cases.rs"]
mod cases;

fn decode(field: &str) -> Vec<u8> {
    field
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn public_queries_match_rust() {
    let mut reference = include_str!("term_adapter_surface/plans.txt").lines();
    cases::cases(|name, plan| {
        let fields: Vec<_> = reference.next().unwrap().split(' ').collect();
        assert_eq!(name, fields[0]);
        assert_eq!(plan.code.as_ref(), decode(fields[4]));
        let d: Vec<u64> = decode(fields[5])
            .chunks_exact(8)
            .map(|word| u64::from_le_bytes(word.try_into().unwrap()))
            .collect();
        let check = Check::new(&plan);
        assert_eq!(
            check.iteration_sites() as u64,
            d[0],
            "iteration count {name}"
        );
        assert_eq!(check.has_warnings(), d[1] != 0, "warning flag {name}");
        assert_eq!(check.bounds().len() as u64, d[2], "{name}");
        assert_eq!(check.bounds(), contract_lower::termination_bounds(&plan));
        for (i, (_, v, e)) in check.coverage().rows().enumerate() {
            assert_eq!([v as u64, e as u64], d[3 + 2 * i..5 + 2 * i], "{name}");
        }
        let warnings = contract_lower::termination::plan_warnings(&plan);
        let mut got = Vec::from(u32::try_from(warnings.len()).unwrap().to_le_bytes());
        for w in warnings {
            for v in [
                w.span.line,
                w.span.col,
                w.span.end_col,
                w.span.source_id,
                u32::try_from(w.id.len()).unwrap(),
                u32::try_from(w.message.len()).unwrap(),
            ] {
                got.extend(v.to_le_bytes());
            }
            got.extend(w.id.as_bytes());
            got.extend(w.message.as_bytes());
        }
        assert_eq!(got.repeat(2), decode(fields[7]), "warnings {name}");
    });
    assert!(reference.next().is_none());
}
