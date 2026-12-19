//! @ref LLP 0049.017.012.000#several-source-steps-per-visit
//! Same decomposition as four.lsrm. Compiled twice, once in the
//! scalar object and once with the full client optimization settings.
use super::View;

fn term(v: u32, index: usize) -> u32 {
    if v == 0 { 0 } else { v ^ index as u32 }
}

#[cfg_attr(scalar, unsafe(export_name = "narrow_score"))]
#[cfg_attr(not(scalar), unsafe(export_name = "grouped_score"))]
#[inline(never)]
pub(super) unsafe extern "C" fn score(view: View, bias: u32, out: *mut u32) -> u32 {
    let cells = unsafe { std::slice::from_raw_parts(view.ptr, view.len as usize) };
    let (mut a, mut b) = (bias, 0u32);
    let (chunks, tail) = cells.as_chunks::<4>();
    for (j, &[v, w, x, y]) in chunks.iter().enumerate() {
        let i = 4 * j;
        a = a.wrapping_add(term(v, i));
        b = b.wrapping_add(term(w, i + 1));
        a = a.wrapping_add(term(x, i + 2));
        b = b.wrapping_add(term(y, i + 3));
    }
    for (i, &v) in tail.iter().enumerate() {
        a = a.wrapping_add(term(v, 4 * chunks.len() + i));
    }
    unsafe { *out = a.wrapping_add(b) };
    0
}
