//! @ref LLP 0049.017.013.010#decision-rule
#![crate_type = "lib"]
core::arch::global_asm!(concat!(
    ".text\n.p2align 6\n.globl _expert_delta\n.no_dead_strip _expert_delta\n_expert_delta:\n",
    include_str!("expert.s")
));

#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

/// # Safety
/// Both views cover initialized, aligned, disjoint arrays. The second
/// is exclusively writable, as is the separate result word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_mark(a: View, b: View, mut s: u32, m: u32, out: *mut u32) -> u32 {
    if a.len <= b.len {
        let n = a.len as usize;
        let tags = unsafe { std::slice::from_raw_parts(a.ptr, n) };
        let ages = unsafe { std::slice::from_raw_parts_mut(b.ptr, n) };
        for (tag, age) in tags.iter().zip(ages) {
            let hit = u32::from(*tag & m != 0);
            *age = age.wrapping_add(hit);
            s = s.wrapping_add(hit);
        }
    }
    unsafe { *out = s };
    0
}
