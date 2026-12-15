#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
use exact_core_engine::NavSnapshot;
use std::ffi::c_void;
fn main() {
    // Linux x86_64 MAP_ANONYMOUS | MAP_PRIVATE | MAP_NORESERVE.
    // Touch only the first page. A truncated u32 length would accept 40 bytes.
    unsafe extern "C" {
        fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64)
            -> *mut u8;
        fn munmap(addr: *mut u8, len: usize) -> i32;
    }
    let n = (1usize << 32) + 40;
    // SAFETY: mmap supplies a fresh zero-filled region of n bytes on
    // this platform. It stays mapped through every shared borrow and
    // the result owns its data before the sole munmap call.
    unsafe {
        let p = mmap(std::ptr::null_mut(), n, 3, 0x4022, -1, 0);
        assert_ne!(p as usize, usize::MAX);
        assert!(!p.is_null());
        let b = std::slice::from_raw_parts_mut(p, n);
        b[..4].copy_from_slice(b"EXNV");
        for len in [40, 1usize << 32, n] {
            if len == 40 {
                assert!(NavSnapshot::decode(&b[..len]).is_ok());
                continue;
            }
            let msg = NavSnapshot::decode(&b[..len]).unwrap_err();
            println!("{len} {msg}");
            assert_eq!(msg, "trailing bytes in nav snapshot");
        }
        assert_eq!(munmap(p, n), 0);
    }
}
