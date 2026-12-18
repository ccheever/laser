//! Additional self-contained control. It shares the measured tuned push.
use core::arch::asm;
#[repr(C)]
pub struct Write { ptr: *mut u32, len: u32 }
#[repr(C)]
pub struct Read { ptr: *const u32, len: u32 }

/// Same live disjoint slices and out-result preconditions as tuned_clear.
/// Each iteration writes exactly 128 bytes. No partial tile is possible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn local_clear(history: Write, out: *mut u32) -> u32 {
    let n = history.len;
    let result = if n == 0 || n > 65536 || n & 31 != 0 {
        u32::MAX
    } else {
        unsafe {
            asm!(
                "movi v0.16b, #0",
                "2:",
                "stp q0, q0, [{dst}]",
                "stp q0, q0, [{dst}, #32]",
                "stp q0, q0, [{dst}, #64]",
                "stp q0, q0, [{dst}, #96]",
                "add {dst}, {dst}, #128",
                "subs {count:w}, {count:w}, #32",
                "b.ne 2b",
                dst = inout(reg) history.ptr => _,
                count = inout(reg) n => _,
                out("v0") _,
                options(nostack)
            )
        };
        0
    };
    unsafe { out.write(result) };
    0
}

/// Combine the two alignment tests. Index stays in 0..c in either branch.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn local_peek(history: Read, p: u32, age: u32, out: *mut u64) -> u32 {
    let c = history.len;
    let result = if c > 65536 || p >= c || age >= c || (p | c) & 31 != 0 {
        u64::MAX
    } else {
        let index = if age < p { p - 1 - age } else { c - 1 - (age - p) };
        unsafe { u64::from(history.ptr.add(index as usize).read()) }
    };
    unsafe { out.write(result) };
    0
}
