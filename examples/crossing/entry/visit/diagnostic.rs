//! @ref LLP 0049.017.013.004#selected-results
//! Standalone diagnostic for the excluded Rust subtraction control.
//! No K, generated header, timing code or external dependencies.
#[repr(C)]
pub struct Row {
    ptr: *mut u32,
    len: u32,
}

/// # Safetyn/// Supply two initialized, live, nonoverlapping writable views and a separate output.
#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn subtract(a: Row, b: Row, mut s: u32, out: *mut u32) -> u32 {
    unsafe {
        let l = std::slice::from_raw_parts_mut(a.ptr, a.len as usize);
        let r = std::slice::from_raw_parts_mut(b.ptr, b.len as usize);
        if l.len() <= r.len() {
            for (x, y) in l.iter_mut().zip(r) {
                let (u, v) = (*x, *y);
                *y = u.wrapping_sub(v);
                *x = u.wrapping_add(v);
                s = s.wrapping_sub(*y);
            }
        }
        out.write(s);
    }
    0
}

fn main() {
    let row = |a: &mut [u32; 4]| Row {
        ptr: a.as_mut_ptr(),
        len: 4,
    };
    let mut a = [0; 4];
    let mut b = [0; 4];
    let mut result = 0;
    let seed = 1;
    unsafe {
        subtract(row(&mut a), row(&mut b), seed, &mut result);
    }
    println!("seed {seed} result {result}");
    assert_eq!(result, seed);
}
