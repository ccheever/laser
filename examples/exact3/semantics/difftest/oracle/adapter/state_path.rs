use crate::{
    dt_columns::{lines, slice, Columns},
    dt_ffi,
};
pub(crate) fn value<'a>(
    plan: &exact_plan::Plan,
    step: &'a [String],
    path: &str,
) -> Option<&'a str> {
    let c = Columns::new(plan);
    let (text, ends) = lines(step);
    let span = dt_ffi::dt_state_value(
        &c.types,
        &c.fields,
        &c.roots,
        &c.names,
        &text,
        &ends,
        path.as_bytes(),
    )
    .unwrap();
    slice(step, &ends, span)
}

#[cfg(test)]
const MAX_DEPTH: usize = exact_plan::bytecode::MAX_VALUE_DEPTH as usize;

#[cfg(test)]
fn item(text: &str, index: usize, open: char, _close: char) -> Option<&str> {
    let span =
        dt_ffi::dt_state_item(text.as_bytes(), index.try_into().unwrap(), open == '{').unwrap();
    let start = (span >> 32) as usize;
    (span != u64::MAX).then(|| &text[start..start + (span as u32 as usize)])
}
