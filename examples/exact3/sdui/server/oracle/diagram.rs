use exact_sdui_server::{
    layout_diagram, DiagramEdge, DiagramKind, DiagramNode, DiagramSpec, MAX_DIAGRAM_EDGES,
    MAX_DIAGRAM_NODES,
};
fn put(buf: &mut Vec<u8>, s: &str) {
    buf.extend((s.len() as u32).to_le_bytes());
    buf.extend(s.as_bytes());
}
fn diagrams() {
    let mut specs = include!(env!("DIAGRAM_CASES"));
    let mut seed = 912u32;
    for n in [0, 1, 3, 4, 5, 7, 11, 19, 64] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut spec = DiagramSpec {
            kind: DiagramKind::State,
            nodes: (0..n)
                .map(|i| DiagramNode {
                    id: i.to_string(),
                    label: format!("λ{i}"),
                })
                .collect(),
            edges: (1..n)
                .map(|i| DiagramEdge {
                    from: ((seed as usize) % i).to_string(),
                    to: i.to_string(),
                    label: None,
                })
                .collect(),
        };
        if n <= 19 {
            specs.push(spec.clone())
        }
        if n == 4 || n == 1 || n == 64 {
            spec.kind = DiagramKind::Flowchart;
            specs.push(spec.clone());
            spec.kind = DiagramKind::Sequence;
            specs.push(spec.clone());
            spec.nodes[0].id.clear();
            specs.push(spec);
        }
    }
    let mut dup = specs[0].clone();
    dup.nodes[1].id = dup.nodes[0].id.clone();
    specs.push(dup);
    let mut unknown = specs[0].clone();
    unknown.edges[1].to = "other".into();
    specs.push(unknown);
    // At nine nodes the natural radius 216 is between 190 and 220.
    let mut below_cap = specs.iter().find(|s| s.nodes.len() == 11).unwrap().clone();
    below_cap.nodes.truncate(9);
    below_cap.edges.truncate(8);
    specs.push(below_cap);
    // In the cycle fallback only a strictly forward edge raises a rank.
    for edges in [
        vec![(0, 1), (1, 0)],
        vec![(0, 1), (1, 0), (0, 0)],
        vec![(0, 0)],
        vec![(1, 0)],
        vec![(0, 1)],
        vec![(0, 1), (0, 1)],
        vec![(1, 1), (1, 0), (0, 1)],
        vec![(0, 0); 128],
        vec![(0, 0); 129],
    ] {
        specs.push(DiagramSpec {
            kind: DiagramKind::Flowchart,
            nodes: (0..2)
                .map(|i| DiagramNode {
                    id: format!("n{i}"),
                    label: format!("n{i}"),
                })
                .collect(),
            edges: edges
                .into_iter()
                .map(|(u, v)| DiagramEdge {
                    from: format!("n{u}"),
                    to: format!("n{v}"),
                    label: None,
                })
                .collect(),
        });
    }
    for (i, spec) in specs.iter().enumerate() {
        let mut raw = vec![];
        for n in &spec.nodes {
            put(&mut raw, &n.id);
            put(&mut raw, &n.label)
        }
        for e in &spec.edges {
            put(&mut raw, &e.from);
            put(&mut raw, &e.to);
            if let Some(s) = &e.label {
                put(&mut raw, s)
            } else {
                raw.extend(u32::MAX.to_le_bytes())
            }
        }
        let (code, wire, labels) = match layout_diagram(spec) {
            Ok(d) => (0u64, d.wire.clone(), d.encode_labels_wire().unwrap()),
            Err(e) => {
                let status = match e.as_str() {
                    "diagram has no nodes" => 1,
                    "diagram exceeds 64-node ceiling" => 2,
                    "diagram exceeds 128-edge ceiling" => 3,
                    _ if e.starts_with("invalid or duplicate") => {
                        let j = spec
                            .nodes
                            .iter()
                            .enumerate()
                            .position(|(j, n)| {
                                n.id.is_empty() || spec.nodes[..j].iter().any(|p| p.id == n.id)
                            })
                            .unwrap();
                        (j as u64) << 32 | 4
                    }
                    _ if e.starts_with("diagram edge references") => 1 << 32 | 5,
                    _ => panic!("{e}"),
                };
                (status, vec![], vec![])
            }
        };
        test(
            "diagram",
            i,
            format!(
                "ss_check_diagram(k: {},n: {},m: {},s: {},code: {code},wire: {},labels: {},message: {})",
                spec.kind as u8,
                spec.nodes.len(),
                spec.edges.len(),
                bytes(&raw),
                bytes(&wire),
                bytes(&labels),
                lit(&layout_diagram(spec).err().unwrap_or_default())
            ),
        );
    }
    for (i, name) in ["flowchart", "flow", "sequence", "seq", "state", "State", ""]
        .iter()
        .enumerate()
    {
        test(
            "kind",
            i,
            format!(
                "ss_diagram_kind_from_name({})=={}",
                lit(name),
                DiagramKind::from_name(name).map_or(255, |v| v as u8)
            ),
        )
    }
}
