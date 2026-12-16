fn lo_order(selected: &[&Unit]) -> Vec<u64> {
    let mut bytes=Vec::new();
    let mut rows=Vec::new();
    for unit in selected {
        rows.extend([unit.price(),lo_span(&mut bytes,&unit.id),lo_span(&mut bytes,&text(unit))]);
    }
    let count=u32::try_from(selected.len()).unwrap();
    let words=lo_abi::lo_gate_queue_size(count).unwrap();
    let mut q=vec![0;u32::try_from(words).unwrap() as usize];
    assert!(lo_abi::lo_gate_order(&rows,&bytes,&mut q).unwrap());
    q
}

fn lo_pending(q: &mut [u64], event:u32, payload:usize) -> u32 {
    let result=lo_abi::lo_gate_outcome(event,u32::try_from(payload).unwrap(),q).unwrap();
    assert_ne!(result,9);
    result
}
