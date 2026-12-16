#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::{Attr, File, Node, Span, VisitSpans};
use std::ops::Range;
include!("elements.rs");
include!("syntax_image.rs");
include!("removal_input.rs");
#[cfg(not(adapted))]
include!("old_removal.rs");
#[cfg(adapted)]
include!("new_removal.rs");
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
        let left = edit_structure::Image::read(&file);
        let right = edit_structure::Image::read(next);
        let equal = file == *next;
        println!(
            "{}",
            serde_json::json!([
                "structure",
                left.words,
                left.bytes,
                right.words,
                right.bytes,
                equal
            ])
        );
        equal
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

fn removal_cases() {
    fn table(f: &File) -> Vec<(Span, Vec<Span>)> {
        f.components
            .iter()
            .chain(&f.members)
            .flat_map(|c| Node::walk(&c.view))
            .map(|n| {
                let attrs: &[Attr] = match n {
                    Node::Element { attrs, .. } => attrs,
                    Node::Use { args, .. } => args,
                    _ => &[],
                };
                (n.span(), attrs.iter().map(|a| a.span).collect())
            })
            .collect()
    }
    let file = contract_syntax::parse(removal_program()).unwrap();
    let rows = EditRemoval::new(&file);
    let spans = table(&file);
    for head in spans.iter().map(|r| r.0).chain([Span::point(99, 99)]) {
        for name in [
            "label",
            "alpha",
            "testId",
            "opacity",
            "margin-top",
            "missing",
        ] {
            let mut next = file.clone();
            let range =
                remove(&mut next, head, name).map(|(a, b)| byte_range(removal_program(), a, b));
            let changed = table(&next);
            let mut answer = None;
            for (i, ((_, old), (_, new))) in spans.iter().zip(&changed).enumerate() {
                if old == new {
                    continue;
                }
                let at = old.iter().position(|v| !new.contains(v)).unwrap();
                let mut expected = old.clone();
                expected.remove(at);
                assert_eq!(&expected, new);
                assert!(answer.replace([i + 1, at + 1]).is_none());
            }
            println!(
                "{}",
                serde_json::json!([
                    "remove",
                    rows.nodes,
                    [head.line, head.col, head.end_col, head.source_id],
                    rows.attrs,
                    rows.names,
                    name,
                    answer,
                    range
                ])
            );
        }
    }
}

pub fn cases() {
    equal_cases();
    removal_cases();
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

fn equal_cases() {
    fn normalized(text: &str) -> File {
        let mut file = contract_syntax::parse(text).unwrap();
        file.names = Default::default();
        file.visit_spans(&mut |span| *span = Span::default());
        file
    }
    let source="component App\n  state chosen = true\n  view\n    column\n      text \"A\" testId=\"x\" opacity=1\n      text \"B\" opacity=0.25\n";
    for candidate in [
        source.replace("\"A\"", "\"Z\""),
        source.replace("true", "false"),
        source.replace("0.25", "0.75"),
        source.replace("0.25", "0.2500"),
        source
            .replace("\"A\"", "\"B\"")
            .replace("\"B\" opacity", "\"A\" opacity"),
        source.replace("column", "row"),
        source.replace("chosen", "picked"),
        source.replace("opacity=1", "opacity=-1"),
        source.replace('\n', "\r\n"),
    ] {
        let a = normalized(source);
        let b = normalized(&candidate);
        let left = edit_structure::Image::read(&a);
        let right = edit_structure::Image::read(&b);
        println!(
            "{}",
            serde_json::json!([
                "compare",
                left.words,
                left.bytes,
                right.words,
                right.bytes,
                a == b
            ])
        );
    }
}
