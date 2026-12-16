fn field(dst: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).expect("field exceeds K slice limit");
    u32::try_from(dst.len()).ok().and_then(|n| n.checked_add(4))
        .and_then(|n| n.checked_add(len)).expect("packed diagnostics exceed K slice limit");
    dst.extend(len.to_le_bytes());
    dst.extend(bytes);
}

fn ordered(rows: &mut Vec<PreflightDiagnostic>) {
    u32::try_from(rows.len()).expect("diagnostic count exceeds K slice limit");
    let mut data = Vec::new();
    for row in rows.iter() {
        field(&mut data, row.code.as_bytes());
        let mut file = Vec::new();
        for c in row.file.components() {
            file.extend(c.as_os_str().as_encoded_bytes());
            file.push(0);
        }
        field(&mut data, &file);
        field(&mut data, row.pointer.as_bytes());
        field(&mut data, row.remedy.as_bytes());
        let mut name = Vec::new();
        if let Some(s) = &row.name {
            name.push(1);
            name.extend(s.as_bytes());
        }
        field(&mut data, &name);
    }
    let mut offsets = vec![0; rows.len()];
    let mut order = vec![u32::MAX; rows.len()];
    let count = cli_k::cli_preflight_cases_order(&data, &mut offsets, &mut order).unwrap();
    let mut storage: Vec<_> = rows.drain(..).map(Some).collect();
    rows.extend(order[..usize::try_from(count).unwrap()].iter()
        .map(|&i| storage[i as usize].take().unwrap()));
}
