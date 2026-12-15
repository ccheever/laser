    let raw=plan.code(code);
    let flags: Vec<_>=is_const_derive.iter().map(|v|u32::from(*v)).collect();
    let mut row=[0u32;5];
    let mut scratch=vec![0u64;2*(raw.len()+1)];
    let status=snapshot_abi::code::ce_snapshot_detect_pk_find(raw,&flags,&mut row,&mut scratch).unwrap();
    if status==5 {return None;}
    assert_eq!(status,0);
    // Step contains an external function pointer. Reify the selected span
    // through the evaluator until that dependency consumes K step handles.
    let mut key=raw[row[2] as usize..row[3] as usize].to_vec();
    key.push(Opcode::Return as u8);
    let key_steps=exact_core_eval::lower(&key).ok()?.into();
    Some(PkFind{list_derive_id:row[0],field_idx:row[1],key_steps})
}
