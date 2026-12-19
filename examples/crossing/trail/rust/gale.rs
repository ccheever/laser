#![crate_type="lib"]
#![no_std]
//! Forward slot layout, XOR mask 0. No heap, globals, retained pointer or calls.
//! Core interface is safe; only the C ABI converts disjoint initialized views.
use core::slice;
#[repr(C)] pub struct Read { pub ptr:*const u32, pub len:u32 }
#[repr(C)] pub struct Edit { pub ptr:*mut u32, pub len:u32 }
const MAX:usize=1_048_576;
// SAFETY: used starts within capacity. Each scalar append checks capacity;
// each block append checks all four slots. Removals load only an extant live top.
// Input chunks are loaded only with four words remaining. NEON loads/stores
// accept word alignment. The two-pair fast path has one spare slot and leaves
// the original live prefix unchanged, retaining the value of its last append.
#[inline(always)]
fn feed_inner(edges:&[u32], trail:&mut [u32], start:usize)->u64 {
    if trail.len()>MAX || start>trail.len() {return u64::MAX;}
    unsafe {
        let base=trail.as_mut_ptr();let src=edges.as_ptr();let n=edges.len();let cap=trail.len();
        let mut used=start;let mut done=0usize;
        let mut top=if used==0 {0} else {*base.add(used-1)};
        macro_rules! step {($edge:expr)=>{{
            let edge=$edge;
            if used!=0 && top==edge {used-=1;if used!=0 {top=*base.add(used-1);}}
            else {if used==cap{return ((done as u64)<<32)|used as u64;}*base.add(used)=edge;used+=1;top=edge;}
            done+=1;
        }}}
        while done<n && used!=0 && *src.add(done)==top {
            used-=1;done+=1;if used!=0{top=*base.add(used-1);}
        }
        while done+4<=n {
            let q0=*src.add(done);let q1=*src.add(done+1);let q2=*src.add(done+2);let q3=*src.add(done+3);
            if (used==0 || q0!=top) & (q1!=q0) & (q2!=q1) & (q3!=q2) {
                if used+4<=cap {
                    use core::arch::aarch64::*;
                    vst1q_u32(base.add(used),vld1q_u32(src.add(done)));
                    used+=4;done+=4;top=q3;continue;
                }
            } else if ((q0==q1) & (q2==q3)) && (used==0 || ((top!=q0) & (top!=q2))) {
                if used==cap{return ((done as u64)<<32)|used as u64;}
                *base.add(used)=q2;done+=4;continue;
            }
            step!(q0);step!(q1);step!(q2);step!(q3);
        }
        while done<n {step!(*src.add(done));}
        ((done as u64)<<32)|used as u64
    }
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
pub unsafe extern "C" fn gale_feed(edges:Read,trail:Edit,used:u32,out:*mut u64)->u32 {
    let result=if trail.len as usize>MAX || used>trail.len {u64::MAX} else {
        let e=if edges.len==0 {&[]} else {slice::from_raw_parts(edges.ptr,edges.len as usize)};
        let t=if trail.len==0 {&mut []} else {slice::from_raw_parts_mut(trail.ptr,trail.len as usize)};
        feed(e,t,used)
    };
    out.write(result);0
}
#[no_mangle]
pub unsafe extern "C" fn gale_fare(trail:Read,used:u32,out:*mut u32)->u32 {
    let result=if trail.len as usize>MAX || used>trail.len {u32::MAX} else {
        let t=if trail.len==0 {&[]} else {slice::from_raw_parts(trail.ptr,trail.len as usize)};
        fare(t,used)
    };
    out.write(result);0
}
