// Test the actual Rust slice boundary on 64-bit Unix. The file is sparse,
// unlinked before mapping and private to this process. Only the prefix
// is accessed. No 4 GiB allocation, zero fill or scan is required.
#[cfg(all(unix, target_pointer_width = "64"))]
fn with_prefix(prefix: &[u8], check: impl FnOnce(&[u8])) {
    use std::{ffi::c_void, io::Write, os::fd::AsRawFd};
    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            off: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
    }
    let file = std::env::temp_dir().join(format!("ah-wide-{}", std::process::id()));
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(&file)
        .unwrap();
    std::fs::remove_file(file).unwrap();
    f.write_all(prefix).unwrap();
    let len = (1usize << 32) + prefix.len();
    f.set_len(len as u64).unwrap();
    // SAFETY: PROT_READ, MAP_PRIVATE, offset zero, file covers the
    // requested extent. The callback holds the only loan, until return.
    let p = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0) };
    assert!(!p.is_null() && p as isize != -1);
    check(unsafe { std::slice::from_raw_parts(p.cast::<u8>(), len) });
    assert_eq!(unsafe { munmap(p, len) }, 0);
}

pub fn compare() -> (usize, usize) {
    use super::{decoded, symbols, transforms, video};
    let mut checked = 0;
    for n in [65536, 65537, 98304] {
        let mut wire = vec![0; n];
        wire[..4].copy_from_slice(&crate::video::VIDEO_TAIL_MAGIC.to_le_bytes());
        wire[9] = 1;
        wire[22..26].copy_from_slice(&((n - 26) as u32).to_le_bytes());
        for at in [16383, 32766, 49149] {
            wire[at..at + 4].copy_from_slice("🚲".as_bytes());
        }
        let stock = crate::video::orig_decode(&wire);
        assert!(stock.is_some());
        assert_eq!(stock, video::decode_video_tail(&wire));
        wire[16384] = 0xff;
        assert_eq!(
            crate::video::orig_decode(&wire),
            video::decode_video_tail(&wire)
        );
        let icon = format!("icon|{}|0 0 24 24|evenodd:M3 4L6 7|extra", "s".repeat(n));
        let stock = crate::symbols::orig_encode(&icon);
        assert!(stock.is_some());
        assert_eq!(stock, symbols::encode_symbol(&icon));
        checked += 3;
    }
    let mut sparse = 0;
    #[cfg(all(unix, target_pointer_width = "64"))]
    for prefix in [
        b"DVXE".as_slice(),
        b"CVXE",
        b"FTXE",
        b"icon||0 0 24 24|M1 2L3 4|",
    ] {
        with_prefix(prefix, |s| {
            match prefix {
                b"DVXE" => assert_eq!(crate::video::orig_decode(s), video::decode_video_tail(s)),
                b"CVXE" => assert_eq!(
                    crate::vectors::orig_decode(s),
                    decoded::decode_vector_tail(s)
                ),
                b"FTXE" => assert_eq!(
                    crate::transforms::orig_decode(s),
                    transforms::decode_transform_tail(s)
                ),
                _ => {
                    // SAFETY: the initialized prefix is ASCII and every byte
                    // in the new file's remaining sparse extent is zero.
                    let icon = unsafe { std::str::from_utf8_unchecked(s) };
                    assert_eq!(
                        crate::symbols::orig_encode(icon),
                        symbols::encode_symbol(icon)
                    );
                }
            }
        });
        sparse += 1;
    }
    (checked, sparse)
}
