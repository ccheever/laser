// Independent optimized Rust references. No allocation in these functions.
#[no_mangle]
pub unsafe extern "C" fn rust_unfold(p:*mut u64,n:u32)->u64 {
    let d=std::slice::from_raw_parts_mut(p,n as usize);
    if d.len()<2 {return 1;}
    let mut prev=d[0];
    for word in &mut d[1..] {let raw=*word;if raw==0{return 0;}prev^=raw;*word=prev;}
    1
}
#[no_mangle]
pub unsafe extern "C" fn rust_carry(dp:*const u64,n:u32,up:*const u64,un:u32,ip:*mut u64,ni:u32,ap:*mut u64,na:u32)->u64 {
    if n!=un || n!=ni || n!=na || n%4!=0 {return 0;}
    let d=std::slice::from_raw_parts(dp,n as usize);
    let u=std::slice::from_raw_parts(up,n as usize);
    let inc=std::slice::from_raw_parts_mut(ip,n as usize);
    let a=std::slice::from_raw_parts_mut(ap,n as usize);
    let mut c=[0u64;4];
    for row in (0..n as usize).step_by(4).rev() {
        for j in 0..4 {let m=c[j]&!d[row+j];a[row+j]=m;c[j]=m|u[row+j];inc[row+j]=c[j];}
    }
    1
}
