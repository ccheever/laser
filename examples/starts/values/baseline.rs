// Independent unsafe, scalar Rust baseline. C ABI and the same host contract.
#![no_std]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
#[no_mangle]
pub unsafe extern "C" fn rust_carry(d:*const u64,dn:u32,u:*const u64,un:u32,x:*mut u64,xn:u32,a:*mut u64,an:u32)->u64 {
    if dn!=un || dn!=xn || dn!=an || dn%4!=0 {return 0}
    let mut c=[0u64;4];let mut row=dn as usize;
    while row!=0 { row-=4; for lane in 0..4 {let i=row+lane;let m=c[lane]&!*d.add(i);*a.add(i)=m;c[lane]=m|*u.add(i);*x.add(i)=c[lane];} }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rust_unfold(d:*mut u64,n:u32)->u64 {
    if n<2 {return 1} let mut word=*d;
    for i in 1..n as usize {let raw=*d.add(i);if raw==0{return 0}word^=raw;*d.add(i)=word;}1
}
use core::arch::aarch64::*;
#[no_mangle]
pub unsafe extern "C" fn rust_simd_carry(d:*const u64,dn:u32,u:*const u64,un:u32,x:*mut u64,xn:u32,a:*mut u64,an:u32)->u64 {
    if dn!=un || dn!=xn || dn!=an || dn%4!=0 {return 0}
    let mut c0=vdupq_n_u64(0);let mut c1=vdupq_n_u64(0);let mut row=dn as usize;
    while row!=0 {row-=4;
        let m0=vbicq_u64(c0,vld1q_u64(d.add(row)));
        let m1=vbicq_u64(c1,vld1q_u64(d.add(row+2)));
        vst1q_u64(a.add(row),m0);vst1q_u64(a.add(row+2),m1);
        c0=vorrq_u64(m0,vld1q_u64(u.add(row)));c1=vorrq_u64(m1,vld1q_u64(u.add(row+2)));
        vst1q_u64(x.add(row),c0);vst1q_u64(x.add(row+2),c1);
    }1
}
