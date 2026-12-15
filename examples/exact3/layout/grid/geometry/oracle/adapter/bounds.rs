// The API supplies the resolved lengths. These are the distinctions
// that the grid still needs after resolution, including negative zero.
fn length_code(value: LengthValue) -> u32 {
    match value {
        LengthValue::Auto => 0,
        LengthValue::Keyword(k) => k as u32 + 1,
        v if v.is_zero_px() => 6,
        _ => 7,
    }
}

pub(crate) fn cyclic_baseline(
    s: &BoxStyle, lines: Baselines, last: bool, calc: &CalcTable,
) -> bool {
    let flags = lines.first.is_some() as u32 | ((lines.last.is_some() as u32) << 1)
        | ((last as u32) << 2);
    let axis = |i: usize| {
        let values = [s.size[i], s.min_size[i], s.max_size[i]];
        let [a, b, c] = values.map(length_code);
        let [x, y, z] = values.map(|v| v.reads_basis(calc) as u32);
        [a, b, c, x | (y << 1) | (z << 2)]
    };
    let [a,b,c,d] = axis(0);
    let [e,f,g,h] = axis(1);
    ffi::gd_cyclic_bits(s.writing.mode as u32, flags, a,b,c,d, e,f,g,h).unwrap() != 0
}

fn length_reply(
    value: LengthValue, basis: Option<LayoutUnit>, calc: &CalcTable,
) -> (u32, i32) {
    match resolve_length(value, basis, calc) {
        Ok(None) => (0, 0),
        Ok(Some(v)) => (1, v.raw()),
        Err(e) => (2 + e as u32, 0),
    }
}

fn grid_bounds(
    style: &BoxStyle, axis: usize, offer: LayoutUnit, basis: Option<LayoutUnit>,
    inline: Option<LayoutUnit>, sizes: Option<MinMaxSizes>, calc: &CalcTable,
) -> Result<LayoutUnit, UnitDiagnostic> {
    let edges = box_edges(style, inline, calc)?[axis];
    let min = style.min_size[axis];
    let max = style.max_size[axis];
    let (l, lo) = length_reply(min, basis, calc);
    let (h, hi) = length_reply(max, basis, calc);
    let (pref, a, b) = match sizes {
        Some(s) => (style.size[axis], s.min_content.raw(), s.max_content.raw()),
        None => (LengthValue::Auto, 0, 0),
    };
    let (p, raw) = length_reply(pref, basis, calc);
    let value = ffi::gd_fit_bits(sizes.is_none() as u32, length_code(pref), length_code(min),
        length_code(max), style.box_sizing as u32, edges.raw(), style.gutter_extent(axis).raw(),
        offer.raw(), a, b, p | (l << 4) | (h << 8), raw, lo, hi).unwrap();
    if value >> 32 == 0 { return Ok(LayoutUnit::from_raw(value as i32)); }
    use UnitDiagnostic::*;
    Err([NanInput, ZeroDenominator, Saturated, FactorClamped, NeedsIntrinsicSize][value as u32 as usize])
}

pub(crate) fn resolve_fit_inline_width(
    style: &BoxStyle, offer: LayoutUnit, basis: Option<LayoutUnit>, sizes: MinMaxSizes, calc: &CalcTable,
) -> Result<LayoutUnit, UnitDiagnostic> {
    grid_bounds(style, 0, offer, basis, basis, Some(sizes), calc)
}

pub(crate) fn clamp_stretch(
    style: &BoxStyle, axis: usize, size: LayoutUnit, basis: Option<LayoutUnit>,
    inline: Option<LayoutUnit>, calc: &CalcTable,
) -> Result<LayoutUnit, UnitDiagnostic> {
    grid_bounds(style, axis, size, basis, inline, None, calc)
}
