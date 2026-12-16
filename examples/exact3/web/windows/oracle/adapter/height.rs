use crate::{shared_plan_view as shared, windows_k as k};

fn scan(plan: &Plan, v: &shared::View, live: &mut [u32]) -> i32 {
    let baked = shared::baked(
        plan.regions.len(),
        plan.baked_arms()
            .iter()
            .map(|(id, &arm)| (id.0 as usize, arm as usize)),
    );
    let inputs: Vec<_> = plan.facts.route_inputs.iter().map(|&i| i as u32).collect();
    let mask = k::web_height_scan(
        &v.nodes,
        &v.regions,
        &v.arms,
        &v.bindings,
        &v.handlers,
        &inputs,
        &baked,
        PropId::HeightDragFor as u32,
        live,
    )
    .unwrap();
    assert!(mask >= 0);
    k::observed("height_scan");
    mask
}

pub(crate) fn releases(plan: &Plan) -> bool {
    scan(plan, &shared::view(plan), &mut vec![0; plan.nodes.len()]) & 1 != 0
}

fn shape(plan: &Plan) -> Checked {
    let v = shared::view(plan);
    let mut live = vec![0; plan.nodes.len()];
    if scan(plan, &v, &mut live) == 0 {
        return Ok(HeightDrags::default());
    }
    let facts = plan
        .nodes
        .iter()
        .enumerate()
        .map(|(site, node)| {
            if live[site] == 0 {
                return 0;
            }
            k::flags(&[
                crate::regions::included(plan, node.parent, node.arm),
                crate::bindings::dead_length_site(plan, &node),
                false,
                crate::events::node_has_gesture(plan, site),
            ])
        })
        .collect::<Vec<_>>();
    let words = v
        .strs
        .chunks_exact(2)
        .map(|s| k::WebWindowsWord {
            start: s[0],
            size: s[1],
        })
        .collect::<Vec<_>>();
    let keys = [PropId::Id as u32, PropId::HeightDragFor as u32];
    let mut table = vec![0; 2 * live.len()];
    let mut requests = vec![0; live.len()];
    let mut count = [0];
    let status = k::web_height_view(
        &v.nodes,
        &v.regions,
        &v.arms,
        &v.bindings,
        &plan.code,
        &live,
        &facts,
        &keys,
        &words,
        &v.text,
        &mut vec![0; words.len()],
        &mut vec![0; words.len()],
        &mut vec![0; 6 * live.len()],
        &mut table,
        &mut requests,
        &mut count,
    )
    .unwrap();
    assert!(status >= 0);
    k::observed("height");
    let n = count[0];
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
