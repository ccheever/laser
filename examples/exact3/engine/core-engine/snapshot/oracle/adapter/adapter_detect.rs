    let raw=plan.code(code);
    let flags: Vec<_>=is_const_derive.iter().map(|v|u32::from(*v)).collect();
    let mut row=[0u32;5];
    let mut scratch=vec![0u64;2*(raw.len()+1)];
    let status=snapshot_abi::code::ce_snapshot_detect_pk_find(raw,&flags,&mut row,&mut scratch).unwrap();
    if status==5 {return None;}
    assert_eq!(status,0);
    let key_steps=unpack_steps(&scratch[..row[4] as usize*2]);
    Some(PkFind{list_derive_id:row[0],field_idx:row[1],key_steps})
}
