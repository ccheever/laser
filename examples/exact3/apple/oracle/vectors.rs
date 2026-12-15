use exact_apple_session::{accessibility::*, links::*};
use std::ffi::c_void;

fn flags(r: &Registry) -> u32 {
    let mut value = 0;
    for (i, on) in [r.open_at_creation, r.accessible, r.requests, r.account_requests,
        r.lists, r.list_seek, r.router, r.transport].into_iter().enumerate() {
        value |= u32::from(on) << i;
    }
    #[cfg(target_vendor = "apple")]
    if r.settings.is_some() { value |= 256; }
    if r.row_pairs.is_some() { value |= 512; }
    value
}

fn main() {
    // The two selections and the no-selection control in tests/roles.rs,
    // plus the row-pair export, repeated selection and independent bits.
    let selectors: [unsafe extern "C" fn(*mut c_void); 3] = [
        exact_links_accessibility_walk, exact_links_accessibility_receipts,
        exact_links_accessibility_row_pairs,
    ];
    let mut seed = 0x5eedu32;
    for i in 0..12 {
        let mut r = Registry::core();
        if i > 0 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            r.open_at_creation = seed & 1 != 0;
            r.accessible = seed & 2 != 0;
            r.router = seed & 4 != 0;
            r.transport = seed & 8 != 0;
            if seed & 16 != 0 { r.select_seek(); }
            if seed & 32 != 0 { r.select_account_requests(); }
        }
        for (selector, f) in selectors.iter().enumerate() {
            let mut after = r;
            unsafe { f((&mut after as *mut Registry).cast()) };
            println!("access {selector} {} {}", flags(&r), flags(&after));
        }
    }
}
