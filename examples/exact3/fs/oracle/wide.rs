// Give the actual public API a contiguous 2^32-byte input without
// committing four GiB of physical pages on the shared machine.
use std::io::Write;
use std::os::fd::AsRawFd;

fn main() {
    generated();
    const BLOCK: usize = 8 << 20;
    const EDGE: usize = 1usize << 32;
    const SIZE: usize = EDGE + BLOCK;
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(&vec![b'/'; BLOCK]).unwrap();
    // Reserve the entire extent first. MAP_FIXED replaces only our own
    // reservation with read-only views of the initialized slash block.
    unsafe {
        let start = libc::mmap(
            std::ptr::null_mut(),
            SIZE,
            libc::PROT_NONE,
            libc::MAP_ANON | libc::MAP_PRIVATE,
            -1,
            0,
        );
        assert_ne!(start, libc::MAP_FAILED);
        for at in (0..SIZE).step_by(BLOCK) {
            let ptr = start.cast::<u8>().add(at).cast();
            assert_eq!(
                libc::mmap(
                    ptr,
                    BLOCK,
                    libc::PROT_READ,
                    libc::MAP_PRIVATE | libc::MAP_FIXED,
                    file.as_raw_fd(),
                    0
                ),
                ptr
            );
        }
        // All bytes are ASCII slashes. The file stays open and immutable
        // until the last borrow of the contiguous mapping has ended.
        let s = std::str::from_utf8_unchecked(std::slice::from_raw_parts(start.cast(), SIZE));
        for n in [EDGE, EDGE - 1, EDGE + 1] {
            let path = adapter::normalize(&s[..n]).unwrap();
            let expected = exact_fs::normalize(&s[..n]).unwrap();
            assert_eq!(path.as_os_str(), expected.as_os_str());
            println!("{n} {path:?}");
            assert_eq!(path.as_os_str(), "/");
        }
        assert_eq!(libc::munmap(start, SIZE), 0);
    }
}

fn generated() {
    let seed = 0xa61d01a5u32;
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 8
    };
    let parts = [
        "", "/", "//", ".", "..", "...", ".a", "a.", "\0", "é", "文", "😀", "a/..", "../b", "x/y/",
    ];
    let mut count = 0;
    for i in 0..1_000_000 {
        let window = 1 + next() as usize % 19;
        let mut path = String::new();
        if next() % 5 != 0 {
            path.push('/');
        }
        for j in 0..next() % 15 {
            if j != 0 {
                path.push('/');
            }
            path.push_str(parts[next() as usize % parts.len()]);
        }
        let expected = exact_fs::normalize(&path);
        let actual = adapter::normalize_windows(&path, window);
        match (expected, actual) {
            (Ok(a), Ok(b)) => assert_eq!(a.as_os_str(), b.as_os_str(), "{i} {window} {path:?}"),
            (Err(a), Err(b)) => {
                assert_eq!(a.message(), b.message(), "{i} {window} {path:?}");
                assert_eq!(format!("{a:?}"), format!("{b:?}"), "{i} {window} {path:?}");
            }
            (a, b) => panic!("case {i} window {window} input {path:?} Rust {a:?} K {b:?}"),
        }
        count += 1;
    }
    println!("seed {seed} cases {count}");
}
