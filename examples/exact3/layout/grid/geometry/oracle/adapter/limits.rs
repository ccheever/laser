fn length_kind(value: LengthValue) -> u32 {
    use LengthValue::*;
    match value {
        Auto => 0,
        Px(_) => 1,
        Percent(_) => 2,
        AuthoredPercent(_) => 3,
        Calc(_) => 4,
        Keyword(_) => 5,
    }
}

pub(crate) fn row_dependent_ratio(style: &BoxStyle) -> bool {
    let leaf = match style.leaf_sizing {
        LeafSizing::Intrinsic => 0,
        LeafSizing::Block { .. } => 1,
        LeafSizing::BlockText => 2,
        LeafSizing::Replaced { .. } => 3,
        LeafSizing::Button => 4,
    };
    ffi::gd_row_bits(style.aspect_ratio.is_some() as u32, length_kind(style.size[0]), leaf).unwrap() != 0
}

pub(crate) fn non_scrolling_overflow(s: &BoxStyle) -> bool {
    let g = s.scrollbar_gutter;
    ffi::gd_overflow_bits(s.overflow[0] as u32, s.overflow[1] as u32, s.writing.mode as u32,
        g.top.raw(), g.right.raw(), g.bottom.raw(), g.left.raw()).unwrap() != 0
}

pub(crate) fn box_edges(
    style: &BoxStyle, inline: Option<LayoutUnit>, calc: &CalcTable,
) -> Result<[LayoutUnit; 2], UnitDiagnostic> {
    let b = style.padding_edge_inset();
    let [top, right, bottom, left] = resolve_nonneg_edges(&style.padding, inline, calc)?;
    Ok(pair(ffi::gd_box_bits(style.writing.mode as u32, style.writing.direction as u32,
        b.top.raw(), b.right.raw(), b.bottom.raw(), b.left.raw(),
        top.raw(), right.raw(), bottom.raw(), left.raw()).unwrap()))
}

// Keyword payload tag with zero reserved for all non-keywords.
fn keyword_code(v: LengthValue) -> u32 {
    match v {
        LengthValue::Keyword(k) => k as u32 + 1,
        _ => 0,
    }
}

pub(crate) fn apply_container_inline_keywords(
    style: &BoxStyle, input: &IntrinsicInput, raw: MinMaxSizes, limits: [LayoutUnit; 2],
    edges: LayoutUnit,
) -> MinMaxSizes {
    let flags = input.ignore_inline_bounds as u32 | ((input.ignore_preferred_inline_size as u32) << 1);
    let [min_content, max_content] = pair(ffi::gd_keywords_bits(
        keyword_code(style.size[0]), keyword_code(style.min_size[0]), keyword_code(style.max_size[0]),
        flags, raw.min_content.raw(), raw.max_content.raw(), limits[0].raw(), limits[1].raw(), edges.raw()
    ).unwrap());
    MinMaxSizes { min_content, max_content }
}
