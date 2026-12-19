//! @ref LLP 0049.017.013.006#challenging-the-echo-comparison
#![crate_type = "lib"]

#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

#[inline(always)]
fn step(state: &mut u32, x: &mut u32, y: &mut u32, mask: u32) {
    let (a, b) = (*x, *y);
    let tap = *state & mask;
    *state = (*state ^ a.wrapping_sub(b)).wrapping_add(a.wrapping_add(b));
    *x = a.wrapping_add(tap);
    *y = b.wrapping_sub(tap);
}

#[inline(always)]
fn run<const N: usize>(x: &mut [u32], y: &mut [u32], mut s: u32, mask: u32) -> u32 {
    let (a, tail) = x.as_chunks_mut::<N>();
    let (b, rest) = y.as_chunks_mut::<N>();
    for (l, r) in a.iter_mut().zip(b) {
        for j in 0..N {
            step(&mut s, &mut l[j], &mut r[j], mask);
        }
    }
    for (l, r) in tail.iter_mut().zip(rest) {
        step(&mut s, l, r, mask);
    }
    s
}

macro_rules! schedule {
    ($name:ident, $width:literal) => {
        /// # Safety
        /// Exclusive disjoint initialized views and a separate writable result.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(a: View, b: View, s: u32, mask: u32, out: *mut u32) -> u32 {
            let n = a.len as usize;
            let answer = if a.len > b.len {
                s
            } else {
                let x = unsafe { std::slice::from_raw_parts_mut(a.ptr, n) };
                let y = unsafe { std::slice::from_raw_parts_mut(b.ptr, n) };
                run::<$width>(x, y, s, mask)
            };
            unsafe { out.write(answer) };
            0
        }
    };
}

schedule!(rust_three, 3);
schedule!(rust_four, 4);
schedule!(rust_six, 6);
schedule!(rust_eight, 8);
