fn pair(i: u32,k: bool)->u64 {
    let v=[i as u64;34];
    let at=i%37;
    if k {ffi::gaw_count(&v,at).unwrap()} else {v.get(at as usize).copied().unwrap_or(u64::MAX)}
}
