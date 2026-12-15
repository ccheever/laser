use exact_sdui_wire::WireError;
use ss_bindings::ffi;

impl DiagramKind {
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Flowchart, Self::Sequence, Self::State]
            .get(ffi::ss_diagram_kind_from_name(name.as_bytes()).unwrap() as usize)
            .copied()
    }
}

impl DiagramLowering {
    pub fn encode_labels_wire(&self) -> Result<Vec<u8>, WireError> {
        let mut tape = vec![
            self.width.to_bits() as u64,
            self.height.to_bits() as u64,
            self.labels.len() as u64,
        ];
        let mut text = Vec::new();
        for l in &self.labels {
            tape.extend([l.x, l.y, l.width, l.height].map(|v| v.to_bits() as u64));
            tape.push(((l.text.len() as u64) << 32) | text.len() as u64);
            text.extend(l.text.as_bytes());
        }
        let mut dst = vec![0; 16384];
        let result =
            ffi::ss_diagram_lowering_encode_labels_wire(&text, &mut tape, &mut dst).unwrap();
        match result as u32 {
            0 => {
                dst.truncate((result >> 32) as usize);
                Ok(dst)
            }
            4 => Err(WireError::InvalidTag),
            _ => Err(WireError::BudgetExceeded),
        }
    }
}

pub fn layout_diagram(spec: &DiagramSpec) -> Result<DiagramLowering, String> {
    fn put(buf: &mut Vec<u8>, s: &str) {
        buf.extend((s.len() as u32).to_le_bytes());
        buf.extend(s.as_bytes());
    }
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
    let mut tape = vec![0; 963];
    let mut wire = vec![0; 65536];
    let v = ffi::ss_layout_diagram(
        spec.kind as u32,
        spec.nodes.len() as u32,
        spec.edges.len() as u32,
        &raw,
        &mut tape,
        &mut wire,
    )
    .unwrap();
    let index = (v >> 32) as usize;
    match v as u32 {
        0 => wire.truncate(index),
        1 => return Err("diagram has no nodes".into()),
        2 => return Err("diagram exceeds 64-node ceiling".into()),
        3 => return Err("diagram exceeds 128-edge ceiling".into()),
        4 => {
            return Err(format!(
                "invalid or duplicate diagram node id `{}`",
                spec.nodes[index].id
            ))
        }
        5 => {
            return Err(format!(
                "diagram edge references unknown node `{} -> {}`",
                spec.edges[index].from, spec.edges[index].to
            ))
        }
        e => return Err(format!("diagram vector rejected: {e}")),
    }
    let f = |x: u64| f32::from_bits(x as u32);
    let labels = tape[3..]
        .chunks_exact(5)
        .take(tape[2] as usize)
        .map(|l| {
            let p = l[4] as u32 as usize;
            let n = (l[4] >> 32) as usize;
            DiagramTextLabel {
                x: f(l[0]),
                y: f(l[1]),
                width: f(l[2]),
                height: f(l[3]),
                text: String::from_utf8(raw[p..p + n].to_vec()).unwrap(),
            }
        })
        .collect();
    Ok(DiagramLowering {
        kind: spec.kind,
        width: f(tape[0]),
        height: f(tape[1]),
        labels,
        wire,
    })
}
