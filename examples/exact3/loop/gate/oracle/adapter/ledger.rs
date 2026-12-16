fn lo_span(bytes: &mut Vec<u8>, s: &str) -> u64 {
    let start=u32::try_from(bytes.len()).unwrap();
    bytes.extend_from_slice(s.as_bytes());
    (u64::from(start)<<32)|u64::from(u32::try_from(s.len()).unwrap())
}

fn lo_unreported(verdict: &Verdict, selected: &[&Unit]) -> Vec<u32> {
    let mut bytes=Vec::new();
    let have:Vec<_>=verdict.passed_units.iter().map(|row|row.unit.as_str())
        .chain([&verdict.failures,&verdict.not_started,&verdict.hourly,&verdict.skipped]
               .into_iter().flatten().map(|row|row.unit.as_str()))
        .map(|name|lo_span(&mut bytes,name)).collect();
    let want:Vec<_>=selected.iter().map(|unit|lo_span(&mut bytes,&unit.id)).collect();
    let mut indices=vec![0;selected.len()];
    let n=lo_abi::lo_gate_unreported(&bytes,&have,&want,&mut indices).unwrap();
    assert!(n<=indices.len() as u64);
    indices.truncate(n as usize);
    indices
}

fn lo_removals(bytes:&[u8], files:&[u64])->Vec<u32> {
    let mut indices=vec![0;files.len()/3];
    let n=lo_abi::lo_gate_remove(bytes,files,&mut indices).unwrap();
    assert!(n<=indices.len() as u64);
    indices.truncate(n as usize);
    indices
}
