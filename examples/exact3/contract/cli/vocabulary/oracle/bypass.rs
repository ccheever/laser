// Isolate private adapter entry points. The original modules supply all comparisons.
extern crate self as vocab_k;
include!("bindings.rs");
mod trace;
struct RequireK(trace::Trace);
impl Drop for RequireK {
    fn drop(&mut self) {
        assert!(!self.0.skipped());
    }
}
mod functions;
#[path = "vocab/concepts.rs"]
mod original;
mod raw_functions;
mod vocab;
use functions::copied;
#[path = "probes/concepts.rs"]
mod concepts;
#[path = "probes/views.rs"]
mod views;
mod card {
    include!("probes/card.rs");
    pub fn compare() {
        let v = crate::vocab::projected();
        assert_eq!(section("rules"), v[0]);
        let expected = v[1]
            .split_terminator('\0')
            .collect::<Vec<_>>()
            .chunks_exact(2)
            .map(|pair| (pair[0].to_owned(), pair[1].to_owned()))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(overrides().0, expected.into_iter().collect::<Vec<_>>());
        let (standard, intrinsics) = function_lines();
        assert_eq!(
            format!("  {}\n  {intrinsics}\n\n", standard.join("\n  ")),
            v[2]
        );
        let tags: String = tag_lines()
            .iter()
            .map(|r| {
                format!(
                    "{}\0{}\0{}\0",
                    r.tags.join(" "),
                    r.attrs.join(" "),
                    r.events.join(" ")
                )
            })
            .collect();
        assert_eq!(tags, v[3]);
        assert_eq!(format!("  {}\n", steps().join("\n  ")), v[4]);
        assert_eq!(operations(), v[5]);
        let parts: String = part_calls()
            .iter()
            .map(|(k, v)| format!("{k}\0{v}\0"))
            .collect();
        assert_eq!(parts, v[6]);
        let examples: String = hows()
            .iter()
            .map(|h| format!("{}\0{}\0{}\0{}\0", h.title, h.rule, h.kind, h.code))
            .collect();
        assert_eq!(examples, v[7]);
        assert_eq!(card(), crate::vocab::whole_card());
    }
}
fn main() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{info}");
        std::process::exit(8);
    }));
    use contract::functions as original_functions;
    let f = exact_plan::Stdlib::from_name("slice").unwrap();
    assert_eq!(functions::signature(f), original_functions::signature(f));
    assert_eq!(
        format!("{:?}", functions::functions()),
        format!("{:?}", original_functions::functions())
    );
    assert_eq!(
        format!("{:?}", functions::function("slice")),
        format!("{:?}", original_functions::function("slice"))
    );
    let call = "`a.slice(1)` and `slice(1)`";
    assert_eq!(functions::names(call), raw_functions::reference_names(call));
    let expected = original::concepts();
    let got = concepts::concepts();
    assert_eq!(got.len(), expected.len());
    for (a, b) in got.iter().zip(expected) {
        assert_eq!(
            (a.name, a.title, &a.names, a.answer),
            (b.name, b.title, &b.names, b.answer)
        );
        assert_eq!(a.contract(), b.contract());
    }
    card::compare();
}
