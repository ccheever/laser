pub(crate) fn releases(plan: &Plan) -> bool {
    let events: Vec<_> = plan.view_handlers().map(|h| h.event as u8).collect();
    crate::windows_k::web_height_releases(&events).unwrap()
}

fn shape(plan: &Plan) -> Checked {
    use crate::{projection::props, windows_k as k};
    let mut names = Words::default();
    let mut id = |s: &str| names.push(s);
    let mut rows = vec![0; plan.nodes.len() * 6];
    for (site, node) in plan.nodes.iter().enumerate() {
        let at = site * 6;
        rows[at] = parent(plan, NodesId(site as u32)).map_or(0, |p| p.0 + 1);
        rows[at + 1] = props::binding(plan, site, PropId::Id)
            .and_then(|b| literal(plan, b.expr))
            .map_or(0, &mut id);
        rows[at + 3] = 16;
        if !plan.baked_site(&node) {
            continue;
        }
        let inc = crate::regions::included(plan, node.parent, node.arm);
        let dead = crate::bindings::dead_length_site(plan, &node);
        let release = node
            .handlers
            .iter()
            .any(|h| plan.handler(h).event == EventKind::Heightrelease);
        rows[at + 2] = props::binding(plan, site, PropId::HeightDragFor)
            .map_or(0, |b| literal(plan, b.expr).map_or(u32::MAX, &mut id));
        rows[at + 3] = k::flags(&[
            inc,
            dead,
            release,
            crate::events::node_has_gesture(plan, site),
            true,
        ]);
    }
    let mut table = vec![0; plan.nodes.len() * 2];
    let (_, ranks) = names.ordered();
    let status = k::web_height_resolve(&mut rows, &ranks, &mut table).unwrap();
    let mut requests = vec![0; plan.nodes.len()];
    let n = k::web_height_schedule(&table, &mut requests).unwrap();
    k::observed("height");
    let mut drags = HeightDrags::default();
    drags
        .targets
        .resize(n.try_into().unwrap(), Default::default());
    for (site, entry) in table.chunks_exact(2).enumerate() {
        if status > 1 && status >> 32 == site as i64 {
            let text = k::bytes("drag_error", |dst| {
                k::web_height_message(status as u32, &[], dst).unwrap()
            });
            return Err((NodesId(site as u32), text));
        }
        if requests[site] == 0 {
            continue;
        }
        let target = NodesId(entry[1] - 1);
        {
            let first = drags.spans.len() as u32;
            let node = plan.node(target);
            let choices = match crate::mode::style(plan, &node, StyleId::Transition) {
                None => vec![Transitions::default()],
                Some(binding) => transition_choices(plan, target, &binding)?,
            };
            validate(plan, target, &choices)?;
            for choice in &choices {
                drags.append(choice);
            }
            assert!(k::web_height_target(
                &mut drags.targets,
                requests[site],
                target.0,
                first,
                drags.spans.len() as u32
            )
            .unwrap());
            k::observed("target");
        }
    }
    assert!(status == 0 || status == 1);
    drags.table = table;
    Ok(drags)
}

fn spring_segments(config: SpringConfig) -> (f64, usize) {
    let mut info = [0; 2];
    let _ = crate::windows_k::web_height_spring(
        config.stiffness,
        config.damping,
        config.mass,
        &mut info,
        &mut [],
    )
    .unwrap();
    (f64::from_bits(info[0]), info[1] as usize)
}
fn resting_spring(config: SpringConfig) -> Option<(f64, String)> {
    let (duration, n) = spring_segments(config);
    if n > MAX_SEGMENTS {
        return None;
    }
    let curve = crate::windows_k::bytes("curve", |dst| {
        crate::windows_k::web_height_spring(
            config.stiffness,
            config.damping,
            config.mass,
            &mut [0; 2],
            dst,
        )
        .unwrap()
    });
    Some((duration, curve))
}
