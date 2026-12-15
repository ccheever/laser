// Fixed-width transport shared by the recorder and the adapter.
type Wire = [u64; 128];
fn raw(v: U) -> u64 {
    v.raw() as u32 as u64
}
fn opt(v: Option<U>) -> u64 {
    v.map_or(0, |v| (1 << 32) | raw(v))
}
fn metrics(m: LeafMetrics) -> [u64; 11] {
    let [a, b] = m.contributions;
    [
        0,
        raw(m.size[0]),
        raw(m.size[1]),
        m.has_natural_size as u64,
        raw(a.min_content),
        raw(a.max_content),
        raw(b.min_content),
        raw(b.max_content),
        m.ratio.is_some() as u64,
        m.ratio.unwrap_or_default().to_bits(),
        opt(m.baseline),
    ]
}
fn reply(m: Result<LeafMetrics, LeafFailure>) -> [u64; 11] {
    match m {
        Ok(v) => metrics(v),
        Err(e) => {
            let mut v = [0; 11];
            v[0] = 1 + e as u64;
            v
        }
    }
}
fn slot(v: Option<&LeafMemo>) -> [u64; 12] {
    let Some(v) = v else { return [0; 12] };
    let bits = |v: i32| v as u32 as u64;
    [
        1,
        v.epoch.0,
        v.env.0,
        bits(v.min_w),
        bits(v.max_w),
        bits(v.nat_h),
        bits(v.nat_baseline),
        bits(v.nat_block_cap),
        bits(v.last_w),
        bits(v.last_h),
        bits(v.last_baseline),
        bits(v.last_block_cap),
    ]
}
fn sizing(v: LeafSizing) -> [u64; 4] {
    match v {
        LeafSizing::Intrinsic => [0; 4],
        LeafSizing::Block { em } => [1, em[0] as u64, em[1] as u64, 0],
        LeafSizing::BlockText => [2, 0, 0, 0],
        LeafSizing::Replaced { ratio_from_host } => [3, 0, 0, ratio_from_host as u64],
        LeafSizing::Button => [4, 0, 0, 0],
    }
}
fn diagnostic(e: UnitDiagnostic) -> u64 {
    match e {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::Saturated => 2,
        UnitDiagnostic::ZeroDenominator => 3,
        UnitDiagnostic::FactorClamped => 4,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
    }
}
fn resolved(v: Result<Option<U>, UnitDiagnostic>) -> u64 {
    match v {
        Ok(v) => opt(v),
        Err(e) => diagnostic(e) << 40,
    }
}
fn sides(v: LayoutSides) -> [u64; 4] {
    [v.top, v.right, v.bottom, v.left].map(raw)
}
fn offer(a: Available) -> [u64; 2] {
    match a {
        Available::Definite(v) => [0, raw(v)],
        Available::MinContent => [1, 0],
        Available::MaxContent => [2, 0],
    }
}
fn offer_input(tree: &dyn LayoutTree, node: NodeKey, s: &ConstraintSpace) -> Wire {
    let mut w = [0; 128];
    w[0] = 6;
    w[1..3].copy_from_slice(&offer(s.available[0]));
    w[3] = s.fixed[0].is_some() as u64;
    w[4] = tree.has_measured_leaf(node) as u64;
    let style = tree.style(node);
    w[5] = sizing(style.leaf_sizing)[0];
    w[6] = s.ignore_own_size[0] as u64;
    w[7] = style.float as u64;
    w[8] = resolved(resolve_length(
        style.size[0],
        s.percent_basis[0],
        tree.calc_table(),
    ));
    w[9] = style.aspect_ratio.is_some() as u64;
    w[10] = style.position as u64;
    w[11] = tree
        .parent(node)
        .map_or(0, |p| (1 << 32) | tree.style(p).display as u64);
    w
}
fn frame_input(
    source: Option<&dyn MeasureLeaf>,
    space: &ConstraintSpace,
    intrinsic: bool,
    ctx: &StepContext<'_>,
    epoch: Epoch,
    memos: Option<&Pages<LeafMemo>>,
) -> (Wire, Option<&'static str>) {
    let mut w = [0; 128];
    let tree = ctx.tree;
    let node = ctx.node;
    let style = tree.style(node);
    let text = tree.text_style(node);
    let unsupported = text
        .properties
        .as_ref()
        .and_then(|p| p.unsupported_measurement(text, style.writing));
    w[0] = 8;
    w[1] = intrinsic as u64;
    w[2] = u64::from(!tree.children(node).is_empty());
    w[3] = u64::from(!tree.text(node).is_empty());
    w[4] = unsupported.is_some() as u64;
    w[5..9].copy_from_slice(&sizing(style.leaf_sizing));
    w[9] = style.writing.mode as u64;
    w[10] = style.position as u64;
    w[11..15].copy_from_slice(&style.inset.map(|s| (s != LengthValue::Auto) as u64));
    w[15..17].copy_from_slice(&style.overflow.map(|o| o as u64));
    w[17] = style.box_sizing as u64;
    w[18] = style.aspect_ratio_content_box as u64;
    w[19] = style.aspect_ratio.is_some() as u64;
    if let Some(a) = style.aspect_ratio {
        w[20..22].copy_from_slice(&a.leaf_wire_bits());
    }
    w[22] = text.font.size.to_bits() as u64;
    let calc = tree.calc_table();
    let basis = space.percent_basis;
    match resolve_nonneg_edges(&style.padding, basis[0], calc) {
        Ok(p) => w[24..28].copy_from_slice(&p.map(raw)),
        Err(e) => w[23] = diagnostic(e),
    }
    w[28..32].copy_from_slice(&sides(style.padding_edge_inset()));
    w[32..36].copy_from_slice(&sides(style.border));
    for a in 0..2 {
        w[36 + a] = raw(style.gutter_extent(a));
        let base = 38 + a * 16;
        for (i, len) in [style.size[a], style.min_size[a], style.max_size[a]]
            .into_iter()
            .enumerate()
        {
            let code = match len {
                LengthValue::Auto => 256,
                LengthValue::Keyword(k) => 1 + k as u64,
                // Carry the original minimum through fixed-point rounding.
                LengthValue::Px(px) if i == 1 => 2048 | (u64::from(px.to_bits()) << 32),
                _ => 0,
            };
            w[base + i * 2] = code
                | ((len.reads_basis(calc) as u64) << 9)
                | ((len.is_percentage_in(calc) as u64) << 10);
            w[base + i * 2 + 1] = resolved(resolve_length(len, basis[a], calc));
        }
        w[base + 6] = opt(space.fixed[a].map(|v| v.0));
        w[base + 7] = space.fixed[a].is_some_and(|v| v.1.0) as u64;
        w[base + 8..base + 10].copy_from_slice(&offer(space.available[a]));
        w[base + 10] = space.ignore_own_size[a] as u64;
        w[base + 11] = space.ignore_own_bounds[a] as u64;
        // The resolver floors at its edges argument. K applies the actual
        // edge floor when converting this margin-adjusted offer to content.
        w[base + 12] = resolved(resolve_stretch(style, a, basis[a], basis[0], U::MIN, calc));
    }
    w[51] = u64::from(ctx.key.is_none());
    w[70] = resolved(resolve_length(style.min_size[0], Some(U::ZERO), calc));
    w[71] = basis[0].is_some() as u64;
    w[72] = space.new_formatting_context as u64;
    w[73] = opt(space.bfc_offset.map(|v| v.y));
    w[74] = raw(space.margin_strut.positive);
    w[75] = raw(space.margin_strut.negative);
    w[76] = space.exclusions.map_or(0, |v| (1 << 32) | v.0 as u64);
    w[77] = source.is_some() as u64;
    w[78] = source.is_some_and(|s| s.natural_block_is_final()) as u64;
    w[79] = memos.is_some() as u64;
    w[80] = epoch.0;
    w[81] = space.env.0;
    w[82..94].copy_from_slice(&slot(memos.and_then(|m| m.get(&node))));
    (w, unsupported)
}
