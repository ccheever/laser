fn pair(i: u32,k: bool)->u64 {
    let v=[i as u64;6];
    let at=i%9;
    if k {ffi::gwn_count(&v,at).unwrap()} else {v.get(at as usize).copied().unwrap_or(u64::MAX)}
}
