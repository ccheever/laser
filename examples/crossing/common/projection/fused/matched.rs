// @ref LLP 0049.017.014#register-returns
#[repr(C)]
pub struct View<T> {
    data: *const T,
    len: u32,
}

impl<T> View<T> {
    // All slices come from the locked, initialized store.
    unsafe fn items(&self) -> &[T] {
        if self.len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.data, self.len as usize) }
    }
}

// A second implementation, independent of K's index computation.
// The host supplies a private, disjoint four-byte output.
#[no_mangle]
pub unsafe extern "C" fn rust_copy_word(
    ids: View<u64>,
    incarnation: u64,
    owner: u64,
    id: u64,
    pins: View<u32>,
    lengths: View<u32>,
    slab: View<u8>,
    width: u32,
    pos: u32,
    out: *mut u8,
) -> bool {
    if incarnation == 0 || incarnation != owner || id == 0 {
        return false;
    }
    let read = || {
        let row = unsafe { ids.items() }.iter().position(|&x| x == id)?;
        let b = unsafe { pins.items() }.get(row)?.checked_sub(1)? as usize;
        let bytes = *unsafe { lengths.items() }.get(b)?;
        let at = pos as usize * 4;
        if at + 4 > bytes.min(width) as usize {
            return None;
        }
        let base = (b * width as usize).checked_add(at)?;
        (base.checked_add(4)? <= slab.len as usize).then_some(base)
    };
    match read() {
        Some(base) => {
            // Only the requested bytes need be initialized.
            unsafe { std::ptr::copy_nonoverlapping(slab.data.add(base), out, 4) };
            true
        }
        None => false,
    }
}
