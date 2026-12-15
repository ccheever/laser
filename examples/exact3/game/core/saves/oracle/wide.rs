// Exercise 64-bit total lengths without touching the 4 GiB allocator payload.
// This probe uses a private zero-filled mapping on the two supported hosts.
use exact_game_core::{Identity, Sim};
use std::ffi::c_void;

extern "C" {
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64)
        -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}
#[cfg(target_os = "linux")]
const ANON: i32 = 0x20;
#[cfg(target_os = "macos")]
const ANON: i32 = 0x1000;

fn main() {
    let len = (1usize << 32) + 113;
    // SAFETY: anonymous private read/write mapping, no aliases. The loan
    // ends before munmap. Every byte is initialized by the OS.
    let p = unsafe { mmap(std::ptr::null_mut(), len, 3, 2 | ANON, -1, 0) };
    assert_ne!(p as isize, -1);
    assert!(!p.is_null());
    let bytes = unsafe { std::slice::from_raw_parts_mut(p.cast::<u8>(), len) };
    bytes[..8].copy_from_slice(b"EXACT3GS");
    bytes[8] = 5;
    bytes[12] = 29;
    bytes[20] = 46;
    bytes[28] = 60;
    bytes[32..40].copy_from_slice(&0x14819e0325ef024du64.to_le_bytes());
    // Shape 0, no columns or resources, two u64s, empty args.
    for version in [3, 5] {
        bytes[8] = version;
        for total in [
            (1usize << 32) - 1,
            1usize << 32,
            (1usize << 32) + 1,
            len - 1,
        ] {
            let input = total - if version == 3 { 32 } else { 40 };
            if input - 73 > u32::MAX as usize {
                continue;
            }
            bytes[69..73].copy_from_slice(&u32::try_from(input - 73).unwrap().to_le_bytes());
            bytes[input] = if version == 3 { 8 } else { 16 };
            let src = &bytes[..total];
            println!("{total} {:?}", Sim::identity_of(src));
            println!("{total} {:?}", Sim::inspect(src).map(|h| h.identity));
            assert_eq!(
                Sim::inspect_capsule(src).unwrap().identity,
                Identity {
                    logic: 29,
                    content: 46
                }
            );
            println!("{}", Sim::inspect(&bytes[..total + 1]).err().unwrap());
            bytes[input] = 0;
        }
    }
    assert_eq!(unsafe { munmap(p, len) }, 0);
}
