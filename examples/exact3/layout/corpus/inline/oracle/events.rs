// Appended to the scratch recorder only. Observe the original external
// job events, and the omission decisions before publishing the witness.
pub(super) fn event(v: serde_json::Value) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("LC_EVENTS").unwrap())
        .unwrap();
    writeln!(f, "{v}").unwrap();
}

#[test]
fn lc_original_witnesses() {
    use super::{paragraph_edges as p, seeds};
    use exact_layout_block::BlockRule;
    use exact_text::items::PlaceRule as R;
    for (family, cases, rules) in [
        (
            p::FAMILY,
            p::lc_cases(false),
            &[
                R::WrapBeforeNewline,
                R::HyphenBeforeSpace,
                R::BreakSpacesLevel,
                R::SpaceAfterPlace,
            ][..],
        ),
        (
            p::PLACES,
            p::lc_cases(true),
            &[R::OverflowingWord, R::SpaceAfterPlace, R::SeparatedPlaces][..],
        ),
    ] {
        for &rule in rules {
            let rule = BlockRule::Place(rule);
            let rows = seeds::turned_rows(family, &cases, rule, |_, _| {}).unwrap();
            event(serde_json::json!([
                "rows",
                family,
                format!("{rule:?}"),
                rows
            ]));
        }
    }
}
