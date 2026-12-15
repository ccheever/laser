// Run on 64-bit Linux. A private zero mapping avoids committing four GiB.
mod length {
    include!(concat!(env!("OUT_DIR"), "/length.rs"));
}
unsafe extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8;
    fn munmap(addr: *mut u8, len: usize) -> i32;
}

fn main() {
    let n = u32::MAX as usize + 1;
    // PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS. The binding reads only len.
    let ptr = unsafe { mmap(std::ptr::null_mut(), n, 1, 0x22, -1, 0) };
    assert!(!ptr.is_null() && ptr as isize != -1);
    {
        // The mapping is initialized, read-only and valid until munmap.
        let bytes = unsafe { std::slice::from_raw_parts(ptr, n) };
        let short = length::fields_byte_count(&bytes[..n - 1]);
        let long = length::fields_byte_count(bytes);
        println!("{short:?}, {long:?}");
        assert!(matches!(short, Ok(u32::MAX)));
        assert!(matches!(long, Err(length::LaserError::OverflowTrap)));
    }
    assert_eq!(unsafe { munmap(ptr, n) }, 0);
}
