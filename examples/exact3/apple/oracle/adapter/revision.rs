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
    const TABLES: usize = Array::Replaces as usize + 1;
    let frame = &*raw.cast::<Revision>();
    let catalogue: [[u64; 2]; TABLES] = core::array::from_fn(|i| {
        Array::of(i as u32).map(|kind| {
            let (p, n) = frame.array(kind);
            [p.expose_provenance() as u64, n as u64]
        }).unwrap_or_default()
    });
    let request = k::apple_revision_rows(array, Array::Replaces as u32).unwrap();
    let mut loan = [0; 2];
    k::apple_revision_loan(request, catalogue.as_flattened(), &mut loan).unwrap();
    *count = loan[1] as usize;
    ptr::with_exposed_provenance(loan[0] as usize)
}

#[no_mangle]
pub unsafe extern "C" fn exact_revision_release(raw: *mut c_void) {
    if k::apple_revision_release(!raw.is_null()).unwrap() == 2 {
        drop(Box::from_raw(raw.cast::<Revision>()));
        if std::env::var_os("APPLE_TRACE").is_some() { eprintln!("Effect:drop_revision"); }
    }
}
