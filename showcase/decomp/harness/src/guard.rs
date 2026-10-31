// [inferred] Native guard pages supplement sentinel checks: reads as well as writes
// fault at the exact advertised ends. This platform helper is outside all timing.
use std::{ffi::c_void, ptr, slice};
unsafe extern "C" {
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut c_void;
    fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
    fn getpagesize() -> i32;
}
pub struct Guarded {
    base: *mut c_void,
    span: usize,
    ptr: *mut u8,
    len: usize,
}
impl Guarded {
    pub fn new(bytes: &[u8], at_end: bool) -> Self {
        let page = unsafe { getpagesize() } as usize;
        let payload = bytes.len().div_ceil(page).max(1) * page;
        let span = payload + 2 * page;
        let base = unsafe { mmap(ptr::null_mut(), span, 3, 0x1002, -1, 0) };
        assert_ne!(base as isize, -1, "mmap");
        assert_eq!(unsafe { mprotect(base, page, 0) }, 0);
        assert_eq!(
            unsafe { mprotect(base.cast::<u8>().add(page + payload).cast(), page, 0) },
            0
        );
        let ptr = unsafe {
            base.cast::<u8>().add(if at_end {
                page + payload - bytes.len()
            } else {
                page
            })
        };
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        }
        Self {
            base,
            span,
            ptr,
            len: bytes.len(),
        }
    }
    pub fn bytes(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.ptr, self.len) }
    }
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        unsafe { slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}
impl Drop for Guarded {
    fn drop(&mut self) {
        assert_eq!(unsafe { munmap(self.base, self.span) }, 0);
    }
}
