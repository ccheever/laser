#![crate_type="lib"]
#![no_std]
//! Forward slot layout, XOR mask 0. No heap, globals, retained pointer or calls.
//! Core interface is safe; only the C ABI converts disjoint initialized views.
use core::slice;
#[repr(C)] pub struct Read { pub ptr:*const u32, pub len:u32 }
#[repr(C)] pub struct Edit { pub ptr:*mut u32, pub len:u32 }
const MAX:usize=1_048_576;
#[inline(always)]
fn feed_inner(edges:&[u32], trail:&mut [u32], start:usize)->u64 {
    if trail.len()>MAX || start>trail.len() {return u64::MAX;}
    let mut used=start;let mut done=0usize;
    let mut top=if used==0 {0} else {trail[used-1]};
    macro_rules! step {($edge:expr)=>{{
        let edge=$edge;
        if used!=0 && top==edge {
            used-=1;
            if used!=0 {top=match trail.get(used-1){Some(&v)=>v,None=>return u64::MAX};}
        } else {
            match trail.get_mut(used){Some(slot)=>*slot=edge,None=>return ((done as u64)<<32)|used as u64,}
            used+=1; top=edge;
        }
        done+=1;
    }}}
    while used!=0 {
        let edge=match edges.get(done){Some(&v)=>v,None=>break};
        if edge!=top {break;}
        used-=1;done+=1;
        if used!=0 {top=match trail.get(used-1){Some(&v)=>v,None=>return u64::MAX};}
    }
    while let Some(q)=edges.get(done..).and_then(|s|s.first_chunk::<4>()) {
        if (used==0 || q[0]!=top) & (q[1]!=q[0]) & (q[2]!=q[1]) & (q[3]!=q[2]) {
            if let Some(dst)=trail.get_mut(used..).and_then(|s|s.first_chunk_mut::<4>()) {
                *dst=*q;used+=4;done+=4;top=q[3];continue;
            }
        } else if ((q[0]==q[1]) & (q[2]==q[3])) && (used==0 || ((top!=q[0]) & (top!=q[2]))) {
            if let Some(dst)=trail.get_mut(used) {*dst=q[2];done+=4;continue;}
            else {return ((done as u64)<<32)|used as u64;}
        }
        step!(q[0]);step!(q[1]);step!(q[2]);step!(q[3]);
    }
    while let Some(&edge)=edges.get(done){step!(edge);}
    ((done as u64)<<32)|used as u64
}
#[inline(always)]
fn fare_inner(trail:&[u32], used:usize)->u32 {
    if trail.len()>MAX || used>trail.len() {return u32::MAX;}
    let mut sum=used as u32;
    for &edge in &trail[..used] {sum+=edge&255;}
    sum
}

/// Safe Rust interface. Invalid capacity or used returns the maximum output.
#[inline(always)]
pub fn feed(edges:&[u32],trail:&mut [u32],used:u32)->u64 {
    feed_inner(edges,trail,used as usize)
}
/// Safe Rust interface, reading only the live prefix.
#[inline(always)]
pub fn fare(trail:&[u32],used:u32)->u32 {
    fare_inner(trail,used as usize)
}
// SAFETY: The caller supplies initialized, aligned, disjoint ordinary memory;
// null is permitted only at length zero. Check invalid state before view creation.
#[no_mangle]
pub unsafe extern "C" fn rain_feed(edges:Read,trail:Edit,used:u32,out:*mut u64)->u32 {
    let result=if trail.len as usize>MAX || used>trail.len {u64::MAX} else {
        let e=if edges.len==0 {&[]} else {slice::from_raw_parts(edges.ptr,edges.len as usize)};
        let t=if trail.len==0 {&mut []} else {slice::from_raw_parts_mut(trail.ptr,trail.len as usize)};
        feed(e,t,used)
    };
    out.write(result);0
}
#[no_mangle]
pub unsafe extern "C" fn rain_fare(trail:Read,used:u32,out:*mut u32)->u32 {
    let result=if trail.len as usize>MAX || used>trail.len {u32::MAX} else {
        let t=if trail.len==0 {&[]} else {slice::from_raw_parts(trail.ptr,trail.len as usize)};
        fare(t,used)
    };
    out.write(result);0
}
