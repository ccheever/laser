pub fn write(geo: &[u8], m: Motion<'_>) -> Result<Vec<u8>, Refused> {
    crate::count(geo.len())?;
    for (count, stride) in [
        (m.nodes.len(), 13),
        (m.joints.len(), 14),
        (m.clips.len(), 3),
        (m.bindings.len(), 2),
        (m.weights.len(), 5),
    ] {
        crate::capacity(count, stride, 0)?;
    }
    let mut nodes = Vec::new();
    let mut text = Vec::new();
    for node in m.nodes {
        nodes.extend([node.parent, node.source, crate::count(node.name.len())?]);
        let Pose {
            translation: t,
            rotation: q,
            scale: s,
        } = node.rest;
        nodes.extend([t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits));
        text.extend_from_slice(node.name.as_bytes());
    }
    let mut joints = Vec::new();
    for j in m.joints {
        joints.extend([j.node, j.parent]);
        joints.extend(j.inverse_bind.0.into_iter().flatten().map(f32::to_bits));
    }
    let mut clips = Vec::new();
    let mut curves = Vec::new();
    let mut keys = Vec::new();
    for c in m.clips {
        clips.extend([
            crate::count(c.name.len())?,
            c.length,
            crate::count(c.curves.len())?,
        ]);
        text.extend_from_slice(c.name.as_bytes());
        for curve in c.curves {
            curves.push(crate::count(curve.len())?);
            for a in curve {
                keys.extend([a.tick, a.interpolation]);
                keys.extend(
                    [a.value, a.out, a.into]
                        .into_iter()
                        .flatten()
                        .map(f32::to_bits),
                );
            }
        }
    }
    let bindings = m
        .bindings
        .iter()
        .flat_map(|b| [b.node, b.weights])
        .collect::<Vec<_>>();
    let mut weights = vec![];
    for w in m.weights {
        weights.push(u32::from_le_bytes(w.joints));
        weights.extend(w.weights.map(f32::to_bits));
    }
    for size in [curves.len(), keys.len(), text.len()] {
        crate::count(size)?;
    }
    crate::output(|dst, need| {
        k::ga_write_animation(
            geo, &nodes, &joints, &clips, &bindings, &weights, &curves, &keys, &text, dst, need,
        )
        .unwrap()
    })
}
