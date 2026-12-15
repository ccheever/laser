#[path = "count_input.rs"]
mod count_input;
use crate::co::{ask, k};

/// Refuse a second collection and retain the original declaration site.
pub fn collection_count_error<'a>(
    declarations: impl Iterator<Item = &'a CollectionDecl>,
) -> Option<(TypeError, Span)> {
    let rows = declarations.take(2).collect::<Vec<_>>();
    let name = |i: usize| rows.get(i).map_or("", |x| x.name.as_str());
    let first = rows.first().map_or(String::new(), |x| x.span.to_string());
    let (tag, message) = ask(
        k::ct_collections_count,
        &count_input::flags(&rows),
        name(0),
        &first,
        name(1),
        "",
    );
    let id = match tag {
        0 => return None,
        1 => "type-collection-count",
        2 => "lower-collection-source",
        _ => unreachable!(),
    };
    Some((
        TypeError {
            id,
            message,
            span: rows[1].span,
        },
        rows[0].span,
    ))
}
pub(super) fn window_error(name: &str, span: Span) -> TypeError {
    let (code, message) = ask(k::ct_collections_window, &[], name, "", "", "");
    assert_eq!(code, 1);
    TypeError {
        id: "type-collection-window",
        message,
        span,
    }
}
