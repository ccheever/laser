use exact_plan::Plan;

pub fn project(plan: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut p = vec![0; 60];
    let mut text = Vec::new();
    let mut strings = Vec::new();
    let mut append = |s: &str| {
        let id = (strings.len() / 2) as u32;
        strings.extend([text.len() as u32, s.len() as u32]);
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
    p[0] = p.len() as u32;
    p[1] = plan.actions.len() as u32;
    for r in plan.actions.iter() {
        p.extend([
            r.name.0,
            r.params.start,
            r.params.len as u32,
            r.writes.start,
            r.writes.len as u32,
            r.body.offset,
            r.body.len as u32,
        ]);
    }
    p[2] = p.len() as u32;
    p[3] = plan.derives.len() as u32;
    for r in plan.derives.iter() {
        p.extend([
            r.body.offset,
            r.body.len as u32,
            r.owner.map_or(u32::MAX, |v| v.0),
            r.unsettled as u32,
            r.ty.0,
            r.name.0,
        ]);
    }
    p[4] = p.len() as u32;
    p[5] = plan.bindings.len() as u32;
    for r in plan.bindings.iter() {
        p.extend([r.expr.offset, r.expr.len as u32, r.kind as u32, r.id as u32]);
    }
    p[6] = p.len() as u32;
    p[7] = plan.regions.len() as u32;
    for r in plan.regions.iter() {
        p.extend([
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.kind as u32,
            r.subject.offset,
            r.subject.len as u32,
            r.key.offset,
            r.key.len as u32,
            r.arms.start,
            r.arms.len as u32,
        ]);
    }
    p[8] = p.len() as u32;
    p[9] = plan.handlers.len() as u32;
    for r in plan.handlers.iter() {
        p.extend([r.args.start, r.args.len as u32, append(r.event.name())]);
    }
    p[10] = p.len() as u32;
    p[11] = plan.args.len() as u32;
    for r in plan.args.iter() {
        p.extend([r.expr.offset, r.expr.len as u32]);
    }
    p[12] = p.len() as u32;
    p[13] = plan.timers.len() as u32;
    for r in plan.timers.iter() {
        p.extend([
            r.name.0,
            r.gate.offset,
            r.gate.len as u32,
            r.key.offset,
            r.key.len as u32,
        ]);
    }
    p[14] = p.len() as u32;
    p[15] = plan.sequences.len() as u32;
    for r in plan.sequences.iter() {
        p.extend([
            r.name.0,
            r.gate.offset,
            r.gate.len as u32,
            r.key.offset,
            r.key.len as u32,
            r.tracks.offset,
            r.tracks.len as u32,
            r.bpm.offset,
            r.bpm.len as u32,
            r.from.offset,
            r.from.len as u32,
            r.count_in.offset,
            r.count_in.len as u32,
            r.clock.offset,
            r.clock.len as u32,
            r.clock_out.offset,
            r.clock_out.len as u32,
        ]);
    }
    p[16] = p.len() as u32;
    p[17] = plan.surface_args.len() as u32;
    for r in plan.surface_args.iter() {
        p.extend([r.expr.offset, r.expr.len as u32]);
    }
    p[18] = p.len() as u32;
    p[19] = plan.route_guards.len() as u32;
    for r in plan.route_guards.iter() {
        p.extend([r.predicate.offset, r.predicate.len as u32]);
    }
    p[20] = p.len() as u32;
    p[21] = plan.slots.len() as u32;
    for r in plan.slots.iter() {
        p.extend([
            r.name.0,
            r.ty.0,
            r.init.offset,
            r.init.len as u32,
            r.owner.map_or(u32::MAX, |v| v.0),
            r.persist as u32,
            r.late as u32,
        ]);
    }
    p[22] = p.len() as u32;
    p[23] = plan.resource_pages.len() as u32;
    for r in plan.resource_pages.iter() {
        p.extend([
            r.resource.0,
            r.cursor_ty.0,
            r.query_key_expr.offset,
            r.query_key_expr.len as u32,
            r.next_expr.offset,
            r.next_expr.len as u32,
        ]);
    }
    p[24] = p.len() as u32;
    p[25] = plan.resources.len() as u32;
    for r in plan.resources.iter() {
        p.extend([
            r.name.0,
            r.ty.0,
            r.each.start,
            r.each.len as u32,
            r.args.start,
            r.args.len as u32,
            r.gate.start,
            r.gate.len as u32,
        ]);
    }
    p[26] = p.len() as u32;
    p[27] = plan.nodes.len() as u32;
    for r in plan.nodes.iter() {
        p.extend([
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.bindings.start,
            r.bindings.len as u32,
            r.handlers.start,
            r.handlers.len as u32,
            r.surface.map_or(u32::MAX, |v| v.0),
        ]);
    }
    p[28] = p.len() as u32;
    p[29] = plan.arms.len() as u32;
    for r in plan.arms.iter() {
        p.extend([r.region.0]);
    }
    p[30] = p.len() as u32;
    p[31] = plan.looks.len() as u32;
    for r in plan.looks.iter() {
        p.extend([r.node.0, r.bindings.start, r.bindings.len as u32]);
    }
    p[32] = p.len() as u32;
    p[33] = plan.surfaces.len() as u32;
    for r in plan.surfaces.iter() {
        p.extend([r.args.start, r.args.len as u32]);
    }
    p[34] = p.len() as u32;
    p[35] = plan.types.len() as u32;
    for r in plan.types.iter() {
        p.extend([
            r.kind as u32,
            r.elem.map_or(u32::MAX, |v| v.0),
            r.fields.start,
            r.fields.len as u32,
        ]);
    }
    p[36] = p.len() as u32;
    p[37] = plan.fields.len() as u32;
    for r in plan.fields.iter() {
        p.extend([r.ty.0]);
    }
    p[38] = p.len() as u32;
    p[39] = plan.mutations.len() as u32;
    for r in plan.mutations.iter() {
        p.extend([r.name.0, r.slot.0]);
    }
    p[40] = p.len() as u32;
    p[41] = plan.writes.len() as u32;
    for r in plan.writes.iter() {
        p.extend([r.slot.0]);
    }
    p[42] = p.len() as u32;
    p[43] = plan.params.len() as u32;
    for r in plan.params.iter() {
        p.extend([r.name.0, r.ty.0]);
    }
    p[44] = p.len() as u32;
    p[45] = plan.component_defs.len() as u32;
    for r in plan.component_defs.iter() {
        p.extend([r.arm.0, r.props.start, r.props.len as u32]);
    }
    p[46] = p.len() as u32;
    p[47] = plan.component_uses.len() as u32;
    for r in plan.component_uses.iter() {
        p.extend([
            r.def.0,
            r.parent.map_or(u32::MAX, |v| v.0),
            r.arm.map_or(u32::MAX, |v| v.0),
            r.args.start,
            r.args.len as u32,
        ]);
    }
    p[48] = p.len() as u32;
    p[49] = plan.component_use_frames.len() as u32;
    for r in plan.component_use_frames.iter() {
        p.extend([r.slot_arm.map_or(u32::MAX, |v| v.0)]);
    }
    p[50] = p.len() as u32;
    p[51] = plan.list_maxima.len() as u32;
    for r in plan.list_maxima.iter() {
        p.extend([r.maximum as u32]);
    }
    p[52] = p.len() as u32;
    p[53] = strings.len() as u32 / 2;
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
        spans[5 + 2 * i] = spans.len() as u32;
        spans[6 + 2 * i] = rows.len() as u32;
        for s in rows {
            spans.extend([s.line, s.col, s.end_col, s.source_id]);
        }
    }
    spans
}
#[cfg(oracle)]
pub fn oracle_spans(s: Option<&contract_lower::Sites>) -> Vec<u32> {
    let Some(s) = s else { return Vec::new() };
    span_tables(
        [
            s.actions.iter().map(|x| x.span).collect(),
            s.derives.iter().map(|x| x.span).collect(),
            s.slots.iter().map(|x| x.span).collect(),
            vec![],
            vec![],
            vec![],
            s.resources.iter().map(|x| x.span).collect(),
            s.region_spans.iter().map(|x| x.0).collect(),
            s.nodes.iter().map(|x| x.span).collect(),
        ],
        true,
        Default::default(),
    )
}
