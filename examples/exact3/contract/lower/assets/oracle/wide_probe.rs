extern crate self as asset_ffi;
mod bridge {
    include!("abi/assets.rs");
}
pub use bridge::*;
mod stock_axes;
mod stock_wav;
mod k_axes {
    use crate::stock_axes::Axes;
    include!("loan_axes.rs");
}
mod k_wav {
    use crate::stock_wav::Wav;
    include!("loan_wav.rs");
}
unsafe extern "C" {
    fn zero_pages(n: usize) -> *mut u8;
    fn release_pages(p: *mut u8, n: usize);
}
include!("inputs.rs");
fn probe(_: &[u8]) {}
fn main() {
    let size = (1usize << 32) + 256;
    let p = unsafe { zero_pages(size) };
    // The C helper maps size writable bytes or aborts. The slice
    // and its loans are gone before the mapping is released.
    let bytes = unsafe { std::slice::from_raw_parts_mut(p, size) };
    for start in [(1usize << 32) - 16, u32::MAX as usize] {
        let mut f = font(&[(b"wght", 100., 400., 900.), (b"wdth", 50., 100., 150.)]);
        f[20..24].copy_from_slice(&(start as u32).to_be_bytes());
        let end = start + f.len() - 28;
        bytes[..28].copy_from_slice(&f[..28]);
        bytes[start..end].copy_from_slice(&f[28..]);
        for n in [end - 1, end, size] {
            let a = stock_axes::read(&bytes[..n]);
            assert_eq!(a, k_axes::read(&bytes[..n]));
            assert_eq!(a.wght.is_some(), n >= end);
            println!("sfnt {start} {n} {a:?}");
        }
    }
    bytes[..44].copy_from_slice(b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0JUNK\xff\xff\xff\xff");
    let start = (1usize << 32) + 44;
    bytes[start..start + 8].copy_from_slice(b"data\x08\0\0\0");
    for n in [
        start - 1,
        start + 7,
        start + 8,
        start + 15,
        start + 16,
        size,
    ] {
        let a = stock_wav::parse(&bytes[..n]);
        assert_eq!(a, k_wav::parse(&bytes[..n]));
        println!("wav {n} {a:?}");
    }
    unsafe { release_pages(p, size) };
    let input = std::fs::read("hash-input").unwrap();
    for arg in std::env::args().skip(1) {
        let n = arg.parse::<usize>().unwrap();
        let mut state = [0; 15];
        let mut wav = [0; 4];
        let mut dst = [0; 128];
        loop {
            let offset = state[0] as usize;
            let rc = cl_assets_sound_step(
                3,
                b"/",
                b"/a",
                b"a",
                &[1],
                0,
                true,
                b"",
                &input[offset..n.min(offset + 65536)],
                n as u64,
                &mut state,
                &mut wav,
                &mut dst,
                &mut [0; 3],
            )
            .unwrap();
            if rc == 0 {
                break;
            }
            assert_eq!(rc, 10);
            assert!(state[0] as usize > offset);
        }
        assert_eq!(&wav[..3], &[4, 48000, 1]);
        println!("digest {n} {}", std::str::from_utf8(&dst[..64]).unwrap());
    }
}
