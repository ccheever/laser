//! @ref LLP 0049.017.013.004#discriminators
//! Compile each flavor separately, using the same extern ABI as K.
#![crate_type = "lib"]
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

#[cfg(not(inner))]
#[cfg_attr(calls, unsafe(no_mangle))]
#[cfg_attr(calls, inline(never))]
#[cfg_attr(not(calls), inline(always))]
pub extern "C" fn difference(a: u32, b: u32) -> u32 {
    a.wrapping_sub(b)
}

#[cfg(not(inner))]
#[cfg_attr(calls, unsafe(no_mangle))]
#[cfg_attr(calls, inline(never))]
#[cfg_attr(not(calls), inline(always))]
pub extern "C" fn combine(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

#[cfg(not(inner))]
#[cfg_attr(calls, unsafe(no_mangle))]
#[cfg_attr(calls, inline(never))]
#[cfg_attr(not(calls), inline(always))]
pub extern "C" fn mix(a: u32, b: u32, mask: u32) -> u32 {
    (a ^ mask).wrapping_add(b)
}

// Allow the optimizer to choose internal conventions for private Rust calls.
#[cfg(inner)]
#[inline(never)]
fn difference(a: u32, b: u32) -> u32 {
    a.wrapping_sub(b)
}
#[cfg(inner)]
#[inline(never)]
fn combine(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}
#[cfg(inner)]
#[inline(never)]
fn mix(a: u32, b: u32, mask: u32) -> u32 {
    (a ^ mask).wrapping_add(b)
}

#[inline(always)]
fn lift_loop(left: &mut [u32], right: &mut [u32], mut sum: u32) -> u32 {
    if left.len() > right.len() {
        return sum;
    }
    let mut delta = 0u32;
    for (x, y) in left.iter_mut().zip(right) {
        let (a, b) = (*x, *y);
        let d = difference(a, b);
        *y = d;
        *x = combine(a, b);
        if cfg!(any(calls, inner, original, ordered)) {
            sum = difference(sum, *y);
        } else {
            delta = delta.wrapping_add(d);
        }
    }
    sum = sum.wrapping_sub(delta);
    sum
}

#[cfg(not(ordered))]
#[inline(always)]
fn repair_loop(src: &[u32], dst: &mut [u32], mut sum: u32, mask: u32) -> u32 {
    if src.len() > dst.len() {
        return sum;
    }
    for (&x, y) in src.iter().zip(dst) {
        if x != 0 {
            *y = mix(x, *y, mask);
            sum = sum.wrapping_add(*y);
        }
    }
    sum
}

// Both entries assume the same live, initialized views and separate
// output as the machine selector. Use slices so LLVM sees exclusivity.
#[cfg_attr(ordered, unsafe(export_name = "ordered_lift"))]
#[cfg_attr(inner, unsafe(export_name = "inner_lift"))]
#[cfg_attr(calls, unsafe(export_name = "calls_lift"))]
#[cfg_attr(scalar, unsafe(export_name = "scalar_lift"))]
#[cfg_attr(fast, unsafe(export_name = "fast_lift"))]
pub unsafe extern "C" fn lift(a: View, b: View, seed: u32, out: *mut u32) -> u32 {
    unsafe {
        out.write(lift_loop(
            std::slice::from_raw_parts_mut(a.ptr, a.len as usize),
            std::slice::from_raw_parts_mut(b.ptr, b.len as usize),
            seed,
        ));
    }
    0
}

#[cfg(not(ordered))]
#[cfg_attr(inner, unsafe(export_name = "inner_repair"))]
#[cfg_attr(calls, unsafe(export_name = "calls_repair"))]
#[cfg_attr(scalar, unsafe(export_name = "scalar_repair"))]
#[cfg_attr(fast, unsafe(export_name = "fast_repair"))]
pub unsafe extern "C" fn repair(a: View, b: View, seed: u32, mask: u32, out: *mut u32) -> u32 {
    unsafe {
        out.write(repair_loop(
            std::slice::from_raw_parts(a.ptr, a.len as usize),
            std::slice::from_raw_parts_mut(b.ptr, b.len as usize),
            seed,
            mask,
        ));
    }
    0
}
