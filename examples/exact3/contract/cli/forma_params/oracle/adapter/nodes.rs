fn by_span(map: &Value) -> crate::fp::Packet {
    let mut b = crate::fp::Packet::new(1);
    let rows: Vec<_> = map["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            let tuple = fp_place(&mut b, v);
            b.tuple(&tuple)
        })
        .collect();
    let list = b.list(&rows);
    b.put(0, list);
    b
}

fn nodes_at(
    b: &crate::fp::Packet,
    sources: &crate::sources::Sources,
    span: contract_syntax::Span,
) -> Vec<usize> {
    let path = sources.path(span).to_string_lossy();
    let list = u32::from_le_bytes(b.0[..4].try_into().unwrap()) as usize;
    let n = u32::from_le_bytes(b.0[list..list + 4].try_into().unwrap()) as usize;
    let mut out = vec![0; n];
    let used = cli_k::cli_fp_nodes(&b.0, path.as_bytes(), span.line, span.col, &mut out).unwrap();
    out.truncate(usize::try_from(used).unwrap());
    out.into_iter().map(|i| i as usize).collect()
}
