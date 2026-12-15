use exact_core_data::{Answer, Failure, FetchLink, FetchReply, HttpRequest};
#[cfg(test)]
use exact_js_value::Shape;
use exact_plan::{FetchesRow, Plan, TypesId, Value};
mod k {
    include!(concat!(env!("FETCH_OUT"), "/abi/fetch.rs"));
}
pub(crate) mod wire;
#[cfg(test)]
use wire::execute;
use wire::Wire;
mod select;
pub use select::{Counts, MappedFieldFailure};
mod listed;
pub use listed::{listed, listing};
mod paging;
pub use paging::*;
mod http;
use http::{failure, page, request};

pub const FETCHES: FetchLink = FetchLink {
    request,
    reply,
    failure: None,
    page: None,
};
pub const FAILURE_RECORDS: FetchLink = FetchLink {
    failure: Some(failure),
    ..FETCHES
};
pub const fn with_pages(link: FetchLink) -> FetchLink {
    FetchLink {
        page: Some(if link.failure.is_some() {
            page::<true>
        } else {
            page::<false>
        }),
        ..link
    }
}
fn apply<'a>(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&'a Value>,
    flags: u32,
    paths: &[String],
    cursor: Option<&str>,
    budget: (u64, usize),
) -> Wire<'a> {
    let mut a = Wire::new();
    let Ok(shape) = a.plan(p, ty, paths) else {
        return Wire::default();
    };
    a.w[2] = shape;
    wire::project(
        a,
        p.str(row.pointer),
        held,
        flags
            | if k::fetch_graphql(p.str(row.body).as_bytes()).unwrap() {
                4
            } else {
                0
            },
        paths,
        cursor,
        s,
        budget,
    )
    .unwrap_or_default()
}
fn reply(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8], held: Option<&Value>) -> Option<Value> {
    decode(p, row, ty, s, held).0
}
pub fn decode(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
) -> (Option<Value>, Counts) {
    let a = apply(p, row, ty, s, held, 0, &[], None, (0, 0));
    (a.result(), a.counts())
}
pub fn decode_bound(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8]) -> (Option<Value>, Counts) {
    let (v, _, c) = decode_bound_flat(p, row, ty, s);
    (v, c)
}
pub fn decode_bound_flat(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
) -> (Option<Value>, Option<MappedFieldFailure>, Counts) {
    let a = apply(p, row, ty, s, None, 1, &[], None, (0, 0));
    (a.result(), a.mismatch(), a.counts())
}
pub fn decode_bound_mapped(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    paths: &[String],
    s: &[u8],
) -> (Option<Result<Value, MappedFieldFailure>>, Counts) {
    let a = apply(p, row, ty, s, None, 3, paths, None, (0, 0));
    (
        a.result().map(Ok).or_else(|| a.mismatch().map(Err)),
        a.counts(),
    )
}
#[cfg(test)]
fn selected<P: select::Numbers>(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
) -> (Option<Value>, Counts) {
    let a = apply(
        p,
        row,
        ty,
        s,
        held,
        256 | select::policy::<P>(),
        &[],
        None,
        (0, 0),
    );
    (a.result(), a.counts())
}
#[cfg(test)]
fn with_selection<T>(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    held: Option<&Value>,
    f: impl FnOnce(&select::Selection) -> T,
) -> T {
    let shape = Shape::from_plan(p, ty).unwrap();
    let pointer: Vec<_> = p
        .str(row.pointer)
        .split('/')
        .skip(1)
        .map(|t| t.replace("~1", "/").replace("~0", "~"))
        .collect();
    f(&select::Selection {
        shape: &shape,
        pointer: &pointer,
        held,
        errors: k::fetch_graphql(p.str(row.body).as_bytes()).unwrap(),
        repeat: false,
    })
}
