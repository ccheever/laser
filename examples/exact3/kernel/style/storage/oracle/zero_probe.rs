#![cfg_attr(storage_bare, no_std)]

// One probe for host rustc and the optional AArch64 execution check.
#[no_mangle]
pub extern "C" fn storage_zeroes(dst: &mut [u32; 8]) {
    let mut at = 0;
    for x in [0.0f32, -0.0] {
        for y in [0.0f32, -0.0] {
            let (a, b) = core::hint::black_box((x, y));
            dst[at] = a.min(b).to_bits();
            dst[at + 1] = a.max(b).to_bits();
            at += 2;
        }
    }
}

#[cfg(not(any(storage_compare, storage_bare)))]
fn main() {
    let mut bits = [0; 8];
    storage_zeroes(&mut bits);
    for pair in bits.chunks_exact(2) {
        println!("{} {}", pair[0], pair[1]);
    }
}

#[cfg(storage_compare)]
extern "C" {
    fn laser_ks_storage_basis(
        unit: u32,
        vw: u32,
        vh: u32,
        screen: bool,
        sw: u32,
        sh: u32,
        second: bool,
        out: &mut u32,
    ) -> u32;
}

#[cfg(storage_compare)]
#[no_mangle]
pub extern "C" fn storage_compare(dst: &mut [u32; 24]) {
    let mut stock = [0; 8];
    storage_zeroes(&mut stock);
    for i in 0..8 {
        dst[i] = stock[i];
        let x = ((i >> 2) as u32) << 31;
        let y = ((i >> 1) as u32) << 31;
        for screen in [false, true] {
            let at = i + if screen { 16 } else { 8 };
            let (vw, vh, sw, sh) = if screen { (1, 2, x, y) } else { (x, y, 1, 2) };
            // The output slot is exclusive for the duration of this ABI call.
            let status = unsafe {
                laser_ks_storage_basis(
                    2 + i as u32 % 2,
                    vw,
                    vh,
                    screen,
                    sw,
                    sh,
                    cfg!(target_arch = "x86_64"),
                    &mut dst[at],
                )
            };
            if status != 0 {
                dst[at] = u32::MAX;
            }
        }
    }
}

#[cfg(all(storage_compare, not(storage_bare)))]
fn main() {
    let mut bits = [0; 24];
    storage_compare(&mut bits);
    for n in bits {
        println!("{n}");
    }
}
