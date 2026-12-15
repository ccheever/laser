pub(crate) fn grid_axis_for(s: &BoxStyle) -> usize {
    let [a, b] = s
        .grid_container
        .auto_repeat
        .each_ref()
        .map(|r| r.is_some() as u32);
    k::gd_grid_axis_for(s.grid.columns.len() as u32, s.grid.rows.len() as u32, a, b).unwrap()
        as usize
}

pub(crate) fn resolve_tolerance(
    s: &BoxStyle,
    text: &TextStyle,
    basis: Option<LayoutUnit>,
    calc: &CalcTable,
) -> Result<(i64, bool), UnitDiagnostic> {
    let (tag, unit) = match s.grid_container.flow_tolerance {
        GridFlowTolerance::Infinite => (0, ZERO),
        GridFlowTolerance::Normal => (1, text.font_size_unit()?),
        GridFlowTolerance::Length(v) => (2, resolve_length(v, basis, calc)?.unwrap_or_default()),
    };
    let word = k::gd_resolve_tolerance(tag, unit.raw()).unwrap();
    Ok((i64::from(word as i32), word >> 32 != 0))
}

pub(crate) fn advance_cursor(
    cursor: usize,
    explicit: bool,
    start: usize,
    span: usize,
    k: usize,
) -> usize {
    k::gd_advance_cursor(
        cursor as u32,
        explicit as u32,
        start as u32,
        span as u32,
        k as u32,
    )
    .unwrap() as usize
}

pub(crate) fn has_item_bit(mask: u64, lane: usize) -> bool {
    k::gd_has_item_bit(mask, lane as u32).unwrap() != 0
}

pub(crate) fn set_item_bit(mask: &mut u64, start: usize, span: usize) {
    *mask = k::gd_set_item_bit(*mask, start as u32, span as u32).unwrap();
}

pub(crate) fn span_extent(
    starts: &[i64],
    sizes: &[LayoutUnit],
    start: usize,
    span: usize,
) -> LayoutUnit {
    let end = start + span - 1;
    LayoutUnit::from_raw(k::gd_span_extent(starts[start], starts[end], sizes[end].raw()).unwrap())
}

pub(crate) fn child_solver(display: Display) -> Solver {
    [Solver::Block, Solver::Flex, Solver::Grid, Solver::Table]
        [k::gd_child_solver(display as u32).unwrap() as usize]
}

fn encode_align(a: GridAlignment) -> [u32; 3] {
    match a {
        GridAlignment::Standard(v) => [0, v as u32, 0],
        GridAlignment::Safe(v) => [1, v as u32, 0],
        GridAlignment::SelfStart { safe } => [2, 0, safe as u32],
        GridAlignment::SelfEnd { safe } => [3, 0, safe as u32],
        GridAlignment::Left { safe } => [4, 0, safe as u32],
        GridAlignment::Right { safe } => [5, 0, safe as u32],
    }
}

pub(crate) fn lanes_item_geometry(
    parent: &BoxGeometry,
    s: &BoxStyle,
    cs: &BoxStyle,
    leaf: bool,
    axis: usize,
    track: i64,
    size: LayoutUnit,
    stack: i64,
    calc: &CalcTable,
) -> Result<ItemGeometry, UnitDiagnostic> {
    let mut input = [0; 28];
    let mut values = [None; 4];
    let pct = parent.basis[0];
    if axis == 1 {
        values = resolve_lengths(cs.margin, [pct; 4], calc)?;
        input[..5].copy_from_slice(&[
            parent.writing.mode as u32,
            parent.writing.direction as u32,
            cs.writing.mode as u32,
            cs.writing.direction as u32,
            s.align_items as u32,
        ]);
        for (i, a) in [
            s.grid_container.justify_items,
            cs.grid_item.justify_self,
            s.grid_container.align_items,
            cs.grid_item.align_self,
        ]
        .into_iter()
        .enumerate()
        {
            input[5 + i * 3..8 + i * 3].copy_from_slice(&encode_align(a));
        }
        input[17..21].copy_from_slice(&values.map(|v| v.unwrap_or_default().raw() as u32));
        input[21..25].copy_from_slice(&values.map(|v| v.is_some() as u32));
        input[25..].copy_from_slice(&[
            cs.aspect_ratio.is_some() as u32,
            cs.leaf_sizing.is_replaced() as u32,
            (cs.size[1] == LengthValue::Auto) as u32,
        ]);
    }
    let mut out = [0; 10];
    let action = k::gd_lanes_item_geometry(
        axis as u32,
        parent.start[0].raw(),
        parent.start[1].raw(),
        track,
        stack,
        size.raw(),
        &input,
        &mut out,
    )
    .unwrap();
    if action == 1 {
        return ItemGeometry::new(
            (parent, s),
            (cs, leaf),
            [(out[0], size), (out[1], ZERO)],
            true,
            calc,
        );
    }
    assert_eq!(action, 2);
    let avail = LayoutUnit::from_raw(out[8] as i32);
    let fixed = if out[9] != 0 {
        Some((
            clamp_stretch(cs, 1, avail, Some(size), pct, calc)?,
            Definite(true),
        ))
    } else {
        None
    };
    Ok(ItemGeometry {
        align: [out[2], out[3]].map(|v| crate::style::decode(v as u32 & 255)),
        safe: [out[2], out[3]].map(|v| v >> 8 != 0),
        margin: [[out[4], out[5]], [out[6], out[7]]].map(|pair| pair.map(|i| values[i as usize])),
        space: ConstraintSpace {
            available: [Available::MaxContent, Available::Definite(avail)],
            fixed: [None, fixed],
            percent_basis: [pct, Some(size)],
            new_formatting_context: true,
            writing: cs.writing,
            env: parent.env,
            ..Default::default()
        },
        origin: [out[0], out[1]],
        size: [ZERO, size],
        fit_inline: false,
    })
}

fn lane_breadth(b: Breadth) -> u32 {
    match b {
        Breadth::Fixed(_) => 0,
        Breadth::Auto => 1,
        Breadth::MinContent => 2,
        Breadth::MaxContent => 3,
        Breadth::Fit(_) => 4,
        Breadth::Flex(_) => 5,
    }
}

fn lane_track(
    s: &BoxStyle,
    geom: &BoxGeometry,
    a: usize,
    repeat: &RepeatPlan,
    calc: &CalcTable,
    count: usize,
    index: usize,
) -> Result<(Track, bool), UnitDiagnostic> {
    let fixed = if a == 0 {
        &s.grid.columns
    } else {
        &s.grid.rows
    };
    let auto = s.grid_container.auto_repeat[a].as_ref();
    let spec = if fixed.is_empty() && auto.is_none() {
        None
    } else {
        repeat.track(index as i64, fixed, auto)
    };
    Track::new(
        index as i64,
        (count, spec),
        &s.grid_container.auto_tracks[a],
        geom.basis[a],
        calc,
    )
}

pub(crate) fn try_resolve_definite_tracks(
    s: &BoxStyle,
    geom: &BoxGeometry,
    a: usize,
    repeat: &RepeatPlan,
    calc: &CalcTable,
) -> Option<(Vec<Track>, LayoutUnit, LayoutUnit)> {
    let fixed = if a == 0 {
        &s.grid.columns
    } else {
        &s.grid.rows
    };
    let count = k::gd_lane_count(repeat.count(fixed.len()) as u64).unwrap();
    if count == 0
        || k::gd_try_resolve_definite_tracks(geom.basis[a].is_some() as u32, count, 0, 0, 0)
            .unwrap()
            == 0
    {
        return None;
    }
    let raw = resolve_length(s.gap[a], geom.basis[a], calc)
        .ok()?
        .unwrap_or_default()
        .raw();
    let gap = LayoutUnit::from_raw(k::gd_lane_gap(raw).unwrap());
    let mut tracks = Vec::with_capacity(count as usize);
    for index in 0..count as usize {
        let (t, cyclic) = lane_track(s, geom, a, repeat, calc, count as usize, index).ok()?;
        if k::gd_try_resolve_definite_tracks(
            1,
            count,
            cyclic as u32,
            lane_breadth(t.min),
            lane_breadth(t.max),
        )
        .unwrap()
            == 0
        {
            return None;
        }
        tracks.push(t);
    }
    let [min, max] = geom.limits[a];
    let inner = finalize_simple_tracks(&mut tracks, gap, geom.basis[a], min, max, geom.align[a]);
    Some((tracks, gap, inner))
}
