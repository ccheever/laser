// A 4 GiB ASCII value backed by one repeated 2 MiB page range. Keep all
// fixed mappings inside the region reserved by the initial file mapping.
use std::{ffi::c_void, fs::File, io::Write, os::fd::AsRawFd};
extern "C" {
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}
pub fn compare() {
    const PART: usize = 2 << 20;
    const SIZE: usize = (1usize << 32) + PART;
    let path = std::env::temp_dir().join(format!("large-{}", std::process::id()));
    let mut file = File::options().create_new(true).read(true).write(true).open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    file.write_all(&vec![b'0'; PART]).unwrap();
    let fd = file.as_raw_fd();
    let mut count = 0;
    unsafe {
        // PROT_READ, MAP_PRIVATE, MAP_FIXED (Linux and Darwin).
        let base = mmap(std::ptr::null_mut(), SIZE, 1, 2, fd, 0);
        assert_ne!(base as isize, -1);
        for at in (PART..SIZE).step_by(PART) {
            let p = base.byte_add(at);
            assert_eq!(mmap(p, PART, 1, 2 | 16, fd, 0), p);
        }
        let bytes = std::slice::from_raw_parts(base.cast::<u8>(), SIZE);
        // Every mapped page is the same initialized ASCII block.
        let s = std::str::from_utf8_unchecked(bytes);
        for tag in [11, 9] {
            for len in [0xffffffff, 0x100000000, 0x100000001] {
                eprintln!("gesture kind={tag} bytes={len}");
                assert!(super::stock::parse_core_gesture_commit(super::NativeEvent::of(tag).unwrap(), &s[..len]).is_none());
                assert_eq!(super::actual(tag, &bytes[..len]), (0, [99; 13]));
                count += 1;
            }
        }
        assert_eq!(munmap(base, SIZE), 0);
    }
    println!("{count}");
}
