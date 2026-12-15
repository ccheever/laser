    assert!(bound.is_empty());
    let (nodes,items)=design_packet::leaf_rows(v);
    let mut limit=items.len()*5;
    loop {
        let mut dst=vec![0;limit];
        let n=crate::ffi::cl_theme_leaves(&nodes,(items.len()-1) as u32,&mut vec![0;limit],&mut dst).unwrap();
        if n!=u32::MAX {
            out.extend(dst[..n as usize].iter().map(|&i|items[i as usize]));
            return;
        }
        limit=limit.checked_mul(2).unwrap();
    }
}
