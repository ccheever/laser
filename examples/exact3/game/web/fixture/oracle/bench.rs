fn pair(i:u32,k:bool)->u64 {
    let now=u64::from(i);
    let at=[0,now+1,u32::MAX as u64,now+2][(i%4) as usize];
    if k {ffi::gwf_tick(now,at).unwrap().into()}
    else if at==u32::MAX as u64 {1} else if at!=0 && now+1==at {2} else {0}
}
