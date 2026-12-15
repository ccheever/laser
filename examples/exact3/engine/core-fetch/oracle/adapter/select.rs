#[cfg(test)]
use super::*;
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub bytes: u64,
    pub numbers: u64,
    pub values: u64,
    pub built: u64,
    pub copied: u64,
    #[cfg(test)]
    pub converted: u64,
    #[cfg(all(test, debug_assertions))]
    pub link_fields: usize,
    #[cfg(all(test, debug_assertions))]
    pub link_bytes: usize,
    #[cfg(debug_assertions)]
    pub kind_inspections: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MappedFieldFailure {
    pub row: usize,
    pub slot: Option<usize>,
    pub expected: &'static str,
    pub actual: &'static str,
}
#[cfg(test)]
pub(crate) struct Selection<'a> {
    pub pointer: &'a [String],
    pub shape: &'a Shape,
    pub errors: bool,
    pub held: Option<&'a Value>,
    pub repeat: bool,
}
#[cfg(test)]
fn trace<'a>(
    s: &[u8],
    sel: &Selection<'a>,
    flags: u32,
    paths: &[String],
    page: Option<&Page>,
) -> Wire<'a> {
    let pointer = sel
        .pointer
        .iter()
        .map(|t| format!("/{}", t.replace('~', "~0").replace('/', "~1")))
        .collect::<String>();
    execute(
        sel.shape,
        page.map(|x| (x.plan, x.ty)),
        &pointer,
        sel.held,
        flags | 256 | if sel.repeat { 8 } else { 0 } | if sel.errors { 4 } else { 0 },
        paths,
        None,
        s,
        page.map_or((0, 0), |x| x.left.get().unwrap()),
    )
}
#[cfg(test)]
fn select<P: Numbers>(s: &[u8], sel: &Selection) -> (Option<Value>, Counts) {
    let a = trace(s, sel, policy::<P>(), &[], None);
    (a.result(), a.counts())
}
#[cfg(test)]
pub(crate) fn select_with(s: &[u8], sel: &Selection, page: Page) -> (Option<Value>, Counts) {
    let a = trace(s, sel, 16, &[], Some(&page));
    page.left.set(match a.t[7] {
        3 => Err(Limit::Aggregate),
        4 => Err(Limit::List(
            std::num::NonZeroU32::new(a.t[12] as u32).unwrap(),
        )),
        _ => Ok((a.t[13], a.t[14] as usize)),
    });
    (a.result(), a.counts())
}
#[cfg(test)]
pub(crate) fn identical(a: &Value, b: &Value) -> bool {
    crate::listed::tests::compared();
    match (a, b) {
        (Value::List(x), Value::List(y)) | (Value::Record(x), Value::Record(y)) => {
            exact_plan::Items::ptr_eq(x, y)
        }
        (Value::Number(x), Value::Number(y)) => x.to_bits() == y.to_bits(),
        (Value::Option(Some(x)), Value::Option(Some(y))) => std::rc::Rc::ptr_eq(x, y),
        _ if a.is_str() => Value::same_str(a, b),
        _ => a == b,
    }
}
#[cfg(test)]
pub(crate) mod bound;
#[cfg(test)]
pub(crate) use bound::*;
#[cfg(test)]
mod paged_tests;
#[cfg(all(test, debug_assertions))]
mod tests;
#[cfg(test)]
mod paged {
    pub mod link {
        pub(crate) use crate::paging::next;
    }
}
