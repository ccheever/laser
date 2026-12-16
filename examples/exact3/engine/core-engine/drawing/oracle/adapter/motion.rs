fn drawing_bindings(p: &Plan, animation: bool) -> Vec<BindingsId> {
    let mut bytes = Vec::new();
    let mut ends = vec![0];
    for s in p.strings.iter() {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    let base = u32::try_from(bytes.len()).unwrap();
    bytes.extend_from_slice(&p.code);
    let mut rows = Vec::new();
    for b in p.bindings.iter() {
        let start = base + b.expr.offset;
        rows.extend([
            ((b.kind as u32) << 16) | u32::from(b.id),
            start,
            start + b.expr.len,
        ]);
    }
    let mut ids = vec![0; p.bindings.len()];
    let n = if animation {
        let mut scratch = vec![0; 4 * ids.len()];
        draw_deps::cl_decode_layers(&rows, &ends, &bytes, &mut scratch, &mut ids).unwrap() >> 32
    } else {
        u64::from(draw_deps::cl_press(&rows, &ends, &bytes, &mut ids).unwrap())
    };
    if std::env::var_os("CE_DRAW_TRACE").is_some() {
        eprintln!("CE_K {:?}", std::thread::current().name());
    }
    ids[..n as usize].iter().copied().map(BindingsId).collect()
}
