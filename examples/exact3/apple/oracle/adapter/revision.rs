use super::*;
use crate::apple_k as k;
#[no_mangle]
pub unsafe extern "C" fn exact_revision_header(raw: *const c_void) -> *const Header {
    match k::apple_revision_header(!raw.is_null()).unwrap() {
        1 => &(*raw.cast::<Revision>()).header,
        _ => ptr::null(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn exact_revision_rows(
    raw: *const c_void, array: u32, count: *mut usize,
) -> *const c_void {
    let word = k::apple_revision_rows(array, Array::Replaces as u32).unwrap();
    let (p, n) = if word == 0 {
        (ptr::null(), 0)
    } else {
        let kind = Array::of(word - 3).expect("valid K row request");
        (*raw.cast::<Revision>()).array(kind)
    };
    *count = n;
    p.cast()
}

#[no_mangle]
pub unsafe extern "C" fn exact_revision_release(raw: *mut c_void) {
    if k::apple_revision_release(!raw.is_null()).unwrap() == 2 {
        drop(Box::from_raw(raw.cast::<Revision>()));
    }
}
