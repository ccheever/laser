pub fn vectors() {
    use exact_gpu_device::{VertexAttribute, VertexFormat, VertexStep};
    let extra = [VertexLayout {
        stride: 4,
        step: VertexStep::Vertex,
        attributes: vec![],
    }];
    let attrs = [VertexLayout {
        stride: 8,
        step: VertexStep::Instance,
        attributes: vec![VertexAttribute {
            location: 7,
            offset: 4,
            format: VertexFormat::Uint32,
        }],
    }];
    let sources = (0..8).map(|i| format!("// module {i}")).collect::<Vec<_>>();
    let request = |i: usize, vertices| ShaderRequest {
        wgsl: &sources[i],
        source_sha256: sha256(sources[i].as_bytes()),
        vertices,
    };
    for n in [1, 8] {
        let mut rows = vec![];
        for i in 0..n {
            rows.extend([request(i, &[]), request(i, &[]), request(i, &extra)]);
        }
        record(Some(rows));
    }
    record(Some(vec![
        request(0, &attrs),
        request(0, &extra),
        request(0, &[]),
        request(0, &attrs),
    ]));
    record(Some(vec![]));
    record(None);
    let first = || ShaderRequest {
        source_sha256: sha256(b"first"),
        wgsl: "first",
        vertices: &[],
    };
    let stale = || ShaderRequest {
        wgsl: "second",
        ..first()
    };
    record(Some(vec![first(), stale()]));
    record(Some(vec![stale()]));
    let text = "@vertex fn vs()->@builtin(position) vec4f{return vec4f(1.);}";
    for s in [
        text.to_string(),
        format!("{text}\n"),
        "".into(),
        "// αβ🌲".into(),
    ] {
        println!(
            "key {} {}",
            crate::hex(s.as_bytes()),
            crate::hex(&exact_gpu_bake::shader_key(&s).unwrap().0)
        );
    }
}

fn record(rows: Option<Vec<ShaderRequest<'_>>>) {
    let mut ledger = GameShaderLedger::new();
    if let Some(rows) = rows {
        ledger.insert("game", rows);
    }
    let inputs = ledger.get("game").map(Vec::as_slice).unwrap_or_default();
    let bytes = ledger_bytes(inputs);
    let mut pairs = Vec::new();
    let code = match select(&ledger, "game") {
        Ok(plan) => {
            for m in plan.0.values() {
                for (i, l) in m.layouts.values().enumerate() {
                    let j = inputs
                        .iter()
                        .position(|r| r.wgsl == m.wgsl && r.vertices == *l)
                        .unwrap();
                    pairs.extend([j as u32, (i == 0) as u32]);
                }
            }
            pairs.len() as u64 / 2
        }
        Err(e) if e.contains("unknown shader census") => 1u64 << 32,
        Err(e) if e.contains("stale source") => 2u64 << 32,
        Err(e) if e.contains("conflicting source") => 3u64 << 32,
        Err(e) => panic!("{e}"),
    };
    println!(
        "game {} {} {} {}",
        ledger.contains_key("game"),
        crate::hex(&bytes),
        code,
        crate::list(&pairs)
    );
}
