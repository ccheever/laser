#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::{Attr, File, Node, Span, VisitSpans};
use std::ops::Range;
include!("elements.rs");
#[cfg(not(adapted))]
include!("stock_proof.rs");
#[cfg(adapted)]
include!("proof_projection.rs");

fn sample(before: &str, after: &str, cut: Range<usize>, literal: Option<&str>) {
    let property = "opacity";
    let mut file = contract_syntax::parse(before).unwrap();
    let head = file.components[0].view[0].span();
    let same = same_except_property(&mut file.clone(), after, head, property, literal);
    let valid = proves_edit(
        before,
        after,
        &cut,
        &mut file.clone(),
        head,
        property,
        literal,
    );
    let prior = remove(&mut file, head, property).is_some();
    let mut parsed = contract_syntax::parse(after).ok();
    let range = parsed
        .as_mut()
        .and_then(|next| remove(next, head, property))
        .map(|(a, b)| byte_range(after, a, b));
    let equal = parsed.as_mut().is_some_and(|next| {
        for item in [&mut file, &mut *next] {
            item.names = Default::default();
            item.visit_spans(&mut |span| *span = Span::default());
        }
        file == *next
    });
    println!(
        "{}",
        serde_json::json!([
            "proof",
            before,
            after,
            cut.start,
            cut.end,
            literal,
            parsed.is_some(),
            range.map(|r| [r.start, r.end]),
            prior,
            equal,
            same,
            valid
        ])
    );
}

pub fn cases() {
    let a = "component App\n  view\n    h1 testId=\"target\" opacity=1\n      text \"Child\"\n";
    let b="component App\n  view\n    h1 testId=\"target\" opacity=0.5\n      text \"Child\" opacity=0.5\n";
    let i = a.find("opacity=1").unwrap() + 8;
    sample(a, b, i..i + 1, Some("0.5"));
    let before="component App\n  view\n    text \"A\" testId=\"x\" opacity=1\n    // Keep this comment.\n    \n";
    let expected = before.replace("opacity=1", "opacity=0.5");
    let start = before.find("opacity=1").unwrap() + 8;
    let cut = start..start + 1;
    for text in [
        expected.clone(),
        expected.replace("Keep this comment.", "Changed comment."),
        expected.replace("    \n", " \n"),
        expected.replacen("  view", "   view", 1),
        expected.replace("0.5", "0.7"),
        expected.replace("0.5", "0.50"),
        expected.replace("0.5", "\""),
        String::new(),
    ] {
        sample(before, &text, cut.clone(), Some("0.5"));
    }
    let absent = before.replace(" opacity=1", "");
    let at = start - 9;
    sample(before, &absent, at..start + 1, None);
    sample(before, &expected, cut.clone(), None);
    sample(before, &absent, cut.clone(), Some("0.5"));
    sample(&absent, &absent, at..at, None);
    sample(&absent, &expected, at..at, Some("0.5"));
    sample(&absent, &expected, at..at, Some("0.50"));
}
