// Additional observations of the public state from original Rust and
// the adapter. This covers deferred comparisons and enum list searches.
pub fn run() {
    use crate::{enums, lists, Ref, Scope, Shapes, Ty, Types};
    use contract_syntax::{Expr, Span};
    let mut types = Types::default();
    types.shapes.expanded_comparison = Some(Default::default());
    let result = enums::as_written(&mut types, |t| t.shapes.expanded_comparison.is_none());
    println!(
        "as-written {result} {}",
        types.shapes.expanded_comparison.is_some()
    );
    let mut shapes = Shapes::default();
    let mut scope = Scope::default();
    scope.push(vec![(
        "color".into(),
        Ref::Param(0),
        Ty::Enum(vec!["red".into(), "blue".into()]),
    )]);
    let span = Span::point(3, 7);
    for track in [false, true] {
        shapes.track_list_maxima = track;
        for needle in ["red", "reed", "green"] {
            let args = [
                Expr::List(
                    vec![
                        Expr::Ident("color".into(), span),
                        Expr::Str("green".into(), span),
                    ],
                    span,
                ),
                Expr::Str(needle.into(), span),
            ];
            println!(
                "search {track} {needle} {:?}",
                lists::infer_call(exact_plan::Stdlib::Includes, &args, span, &scope, &shapes)
            );
        }
    }
}
