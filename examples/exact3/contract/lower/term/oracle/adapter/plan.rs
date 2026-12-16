use exact_plan::Plan;

pub fn checked_width(n: usize) -> Option<u32> {
    u32::try_from(n).ok()
}

pub fn width(n: usize) -> u32 {
    checked_width(n).expect("termination projection exceeds u32")
}

pub fn project(plan: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut p = vec![0; 60];
    let mut text = Vec::new();
    let mut strings = Vec::new();
    let mut append = |s: &str| {
        let id = width(strings.len() / 2);
        width(text.len().checked_add(s.len()).unwrap());
        strings.extend([width(text.len()), width(s.len())]);
        text.extend(s.as_bytes());
        id
    };
    for s in plan.strings.iter() {
        append(s);
    }
    p[56] = append(&plan.snapshot_entry);
    p[57] = plan.router.map_or(u32::MAX, |v| v.0);
    p[58] = plan.locale.map_or(u32::MAX, |v| v.0);
    p[59] = plan.format.map_or(u32::MAX, |v| v.0);
    p[0] = width(p.len());
    p[1] = width(plan.actions.len());
    for r in plan.actions.iter() {
        p.extend([
            r.name.0,
            r.params.start,
            u32::try_from(r.params.len).expect("plan field exceeds u32"),
            r.writes.start,
            u32::try_from(r.writes.len).expect("plan field exceeds u32"),
            r.body.offset,
            u32::try_from(r.body.len).expect("plan field exceeds u32"),
        ]);
    }
    p[2] = width(p.len());
    p[3] = width(plan.derives.len());
    for r in plan.derives.iter() {
        p.extend([
            r.body.offset,
            u32::try_from(r.body.len).expect("plan field exceeds u32"),
            r.owner.map_or(u32::MAX, |v| v.0),
            r.unsettled as u32,
            r.ty.0,
            r.name.0,
        ]);
    }
    p[4] = width(p.len());
    p[5] = width(plan.bindings.len());
    for r in plan.bindings.iter() {
        p.extend([
            r.expr.offset,
            u32::try_from(r.expr.len).expect("plan field exceeds u32"),
            r.kind as u32,
            u32::try_from(r.id).expect("plan field exceeds u32"),
        ]);
    }
    p[6] = width(p.len());
    p[7] = width(plan.regions.len());
    for r in plan.regions.iter() {
        p.extend([
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.kind as u32,
            r.subject.offset,
            u32::try_from(r.subject.len).expect("plan field exceeds u32"),
            r.key.offset,
            u32::try_from(r.key.len).expect("plan field exceeds u32"),
            r.arms.start,
            u32::try_from(r.arms.len).expect("plan field exceeds u32"),
        ]);
    }
    p[8] = width(p.len());
    p[9] = width(plan.handlers.len());
    for r in plan.handlers.iter() {
        p.extend([
            r.args.start,
            u32::try_from(r.args.len).expect("plan field exceeds u32"),
            append(r.event.name()),
        ]);
    }
    p[10] = width(p.len());
    p[11] = width(plan.args.len());
    for r in plan.args.iter() {
        p.extend([
            r.expr.offset,
            u32::try_from(r.expr.len).expect("plan field exceeds u32"),
        ]);
    }
    p[12] = width(p.len());
    p[13] = width(plan.timers.len());
    for r in plan.timers.iter() {
        p.extend([
            r.name.0,
            r.gate.offset,
            u32::try_from(r.gate.len).expect("plan field exceeds u32"),
            r.key.offset,
            u32::try_from(r.key.len).expect("plan field exceeds u32"),
        ]);
    }
    p[14] = width(p.len());
    p[15] = width(plan.sequences.len());
    for r in plan.sequences.iter() {
        p.extend([
            r.name.0,
            r.gate.offset,
            u32::try_from(r.gate.len).expect("plan field exceeds u32"),
            r.key.offset,
            u32::try_from(r.key.len).expect("plan field exceeds u32"),
            r.tracks.offset,
            u32::try_from(r.tracks.len).expect("plan field exceeds u32"),
            r.bpm.offset,
            u32::try_from(r.bpm.len).expect("plan field exceeds u32"),
            r.from.offset,
            u32::try_from(r.from.len).expect("plan field exceeds u32"),
            r.count_in.offset,
            u32::try_from(r.count_in.len).expect("plan field exceeds u32"),
            r.clock.offset,
            u32::try_from(r.clock.len).expect("plan field exceeds u32"),
            r.clock_out.offset,
            u32::try_from(r.clock_out.len).expect("plan field exceeds u32"),
        ]);
    }
    p[16] = width(p.len());
    p[17] = width(plan.surface_args.len());
    for r in plan.surface_args.iter() {
        p.extend([
            r.expr.offset,
            u32::try_from(r.expr.len).expect("plan field exceeds u32"),
        ]);
    }
    p[18] = width(p.len());
    p[19] = width(plan.route_guards.len());
    for r in plan.route_guards.iter() {
        p.extend([
            r.predicate.offset,
            u32::try_from(r.predicate.len).expect("plan field exceeds u32"),
        ]);
    }
    p[20] = width(p.len());
    p[21] = width(plan.slots.len());
    for r in plan.slots.iter() {
        p.extend([
            r.name.0,
            r.ty.0,
            r.init.offset,
            u32::try_from(r.init.len).expect("plan field exceeds u32"),
            r.owner.map_or(u32::MAX, |v| v.0),
            r.persist as u32,
            r.late as u32,
        ]);
    }
    p[22] = width(p.len());
    p[23] = width(plan.resource_pages.len());
    for r in plan.resource_pages.iter() {
        p.extend([
            r.resource.0,
            r.cursor_ty.0,
            r.query_key_expr.offset,
            u32::try_from(r.query_key_expr.len).expect("plan field exceeds u32"),
            r.next_expr.offset,
            u32::try_from(r.next_expr.len).expect("plan field exceeds u32"),
        ]);
    }
    p[24] = width(p.len());
    p[25] = width(plan.resources.len());
    for r in plan.resources.iter() {
        p.extend([
            r.name.0,
            r.ty.0,
            r.each.start,
            u32::try_from(r.each.len).expect("plan field exceeds u32"),
            r.args.start,
            u32::try_from(r.args.len).expect("plan field exceeds u32"),
            r.gate.start,
            u32::try_from(r.gate.len).expect("plan field exceeds u32"),
        ]);
    }
    p[26] = width(p.len());
    p[27] = width(plan.nodes.len());
    for r in plan.nodes.iter() {
        p.extend([
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.bindings.start,
            u32::try_from(r.bindings.len).expect("plan field exceeds u32"),
            r.handlers.start,
            u32::try_from(r.handlers.len).expect("plan field exceeds u32"),
            r.surface.map_or(u32::MAX, |v| v.0),
        ]);
    }
    p[28] = width(p.len());
    p[29] = width(plan.arms.len());
    for r in plan.arms.iter() {
        p.extend([r.region.0]);
    }
    p[30] = width(p.len());
    p[31] = width(plan.looks.len());
    for r in plan.looks.iter() {
        p.extend([
            r.node.0,
            r.bindings.start,
            u32::try_from(r.bindings.len).expect("plan field exceeds u32"),
        ]);
    }
    p[32] = width(p.len());
    p[33] = width(plan.surfaces.len());
    for r in plan.surfaces.iter() {
        p.extend([
            r.args.start,
            u32::try_from(r.args.len).expect("plan field exceeds u32"),
        ]);
    }
    p[34] = width(p.len());
    p[35] = width(plan.types.len());
    for r in plan.types.iter() {
        p.extend([
            r.kind as u32,
            r.elem.map_or(u32::MAX, |v| v.0),
            r.fields.start,
            u32::try_from(r.fields.len).expect("plan field exceeds u32"),
        ]);
    }
    p[36] = width(p.len());
    p[37] = width(plan.fields.len());
    for r in plan.fields.iter() {
        p.extend([r.ty.0]);
    }
    p[38] = width(p.len());
    p[39] = width(plan.mutations.len());
    for r in plan.mutations.iter() {
        p.extend([r.name.0, r.slot.0]);
    }
    p[40] = width(p.len());
    p[41] = width(plan.writes.len());
    for r in plan.writes.iter() {
        p.extend([r.slot.0]);
    }
    p[42] = width(p.len());
    p[43] = width(plan.params.len());
    for r in plan.params.iter() {
        p.extend([r.name.0, r.ty.0]);
    }
    p[44] = width(p.len());
    p[45] = width(plan.component_defs.len());
    for r in plan.component_defs.iter() {
        p.extend([
            r.arm.0,
            r.props.start,
            u32::try_from(r.props.len).expect("plan field exceeds u32"),
        ]);
    }
    p[46] = width(p.len());
    p[47] = width(plan.component_uses.len());
    for r in plan.component_uses.iter() {
        p.extend([
            r.def.0,
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.args.start,
            u32::try_from(r.args.len).expect("plan field exceeds u32"),
        ]);
    }
    p[48] = width(p.len());
    p[49] = width(plan.component_use_frames.len());
    for r in plan.component_use_frames.iter() {
        p.extend([r.slot_arm.map_or(u32::MAX, |v| v.0)]);
    }
    p[50] = width(p.len());
    p[51] = width(plan.list_maxima.len());
    for r in plan.list_maxima.iter() {
        p.extend([u32::try_from(r.maximum).expect("plan field exceeds u32")]);
    }
    p[52] = width(p.len());
    p[53] = width(strings.len() / 2);
    width(p.len().checked_add(strings.len()).unwrap());
    width(plan.code.len());
    p.extend(strings);
    (p, text)
}

pub fn span_tables<const N: usize>(
    tables: [Vec<contract_syntax::Span>; N],
    mapped: bool,
    root: contract_syntax::Span,
) -> Vec<u32> {
    let mut spans = vec![0; 5 + 2 * N];
    spans[..5].copy_from_slice(&[
        mapped as u32,
        root.line,
        root.col,
        root.end_col,
        root.source_id,
    ]);
    for (i, rows) in tables.into_iter().enumerate() {
        spans[5 + 2 * i] = width(spans.len());
        spans[6 + 2 * i] = width(rows.len());
        for s in rows {
            spans.extend([s.line, s.col, s.end_col, s.source_id]);
        }
    }
    width(spans.len());
    spans
}
#[cfg(oracle)]
// Sites keeps the timer and sequence spans crate-private; they are the
// checked root's task and sequence spans (Sites::declared), read here.
pub fn oracle_spans(
    s: Option<(&contract_lower::Sites, &contract_types::Checked)>,
) -> Vec<u32> {
    let Some((s, c)) = s else { return Vec::new() };
    let root = &c.expanded.root;
    span_tables(
        [
            s.actions.iter().map(|x| x.span).collect(),
            s.derives.iter().map(|x| x.span).collect(),
            s.slots.iter().map(|x| x.span).collect(),
            vec![],
            root.tasks.iter().map(|x| x.span).collect(),
            root.sequences.iter().map(|x| x.span).collect(),
            s.resources.iter().map(|x| x.span).collect(),
            s.region_spans.iter().map(|x| x.0).collect(),
            s.nodes.iter().map(|x| x.span).collect(),
        ],
        true,
        Default::default(),
    )
}
#[cfg(oracle)]
// The compile path maps warnings through the checked root as well: nine
// more tables after the source map, as the bridge builds them.
pub fn oracle_checked_spans(
    s: Option<&contract_lower::Sites>,
    c: &contract_types::Checked,
) -> Vec<u32> {
    let r = &c.expanded.root;
    let mapped = |f: &dyn Fn(&contract_lower::Sites) -> Vec<contract_syntax::Span>| s.map_or(vec![], f);
    let mapped_root = |f: &dyn Fn() -> Vec<contract_syntax::Span>| if s.is_some() { f() } else { vec![] };
    span_tables(
        [
            mapped(&|s| s.actions.iter().map(|x| x.span).collect()),
            mapped(&|s| s.derives.iter().map(|x| x.span).collect()),
            mapped(&|s| s.slots.iter().map(|x| x.span).collect()),
            vec![],
            mapped_root(&|| r.tasks.iter().map(|x| x.span).collect()),
            mapped_root(&|| r.sequences.iter().map(|x| x.span).collect()),
            mapped(&|s| s.resources.iter().map(|x| x.span).collect()),
            mapped(&|s| s.region_spans.iter().map(|x| x.0).collect()),
            mapped(&|s| s.nodes.iter().map(|x| x.span).collect()),
            r.actions.iter().map(|x| x.span).collect(),
            r.derives.iter().map(|x| x.span).collect(),
            r.states.iter().map(|x| x.span).collect(),
            vec![],
            r.tasks.iter().map(|x| x.span).collect(),
            r.sequences.iter().map(|x| x.span).collect(),
            r.resources.iter().map(|x| x.span).collect(),
            vec![],
            vec![],
        ],
        s.is_some(),
        r.span,
    )
}
