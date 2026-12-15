include!(concat!(env!("S"), "/abi/gm.rs"));
use exact_gpu_manifest::{decode_metal_manifest, encode_metal_manifest};
use std::{hint::black_box, time::Instant};

fn round_trip(file: &[u8], k: bool) -> Vec<u8> {
    if k {
        let mut entries = vec![0u8; file.len()];
        let len = gm_call(25, 0, file, &mut entries).unwrap();
        assert_eq!(len, file.len() as u64 - 12);
        // Use the same value boundary as the integrated decoder and encoder.
        // Force the round trip through separate, newly allocated arena slots.
        let mut arena = vec![0u8; 2 * file.len()];
        let size = gm_call(32, 75, &entries[..len as usize], &mut arena).unwrap();
        assert!(size <= arena.len() as u64);
        let mut body = vec![0u8; len as usize];
        assert_eq!(gm_call(31, 75, &arena[..size as usize], &mut body), Ok(len));
        let mut encoded = vec![0u8; file.len()];
        assert_eq!(
            gm_call(24, 0, &body, &mut encoded).unwrap(),
            file.len() as u64
        );
        encoded
    } else {
        encode_metal_manifest(&decode_metal_manifest(file).unwrap()).unwrap()
    }
}
unsafe extern "C" {
    fn gm_peak_kib() -> u64;
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "K";
    let file = std::fs::read(concat!(env!("S"), "/two-metal")).unwrap();
    assert_eq!(u64::from_le_bytes(file[12..20].try_into().unwrap()), 2);
    assert_eq!(round_trip(&file, k), file);
    let start = Instant::now();
    for _ in 0..1000 {
        assert_eq!(black_box(round_trip(black_box(&file), k)), file);
    }
    let elapsed = start.elapsed().as_nanos();
    // The C helper takes no pointers and reads only this process's statistics.
    let peak = unsafe { gm_peak_kib() };
    assert_ne!(peak, 0);
    println!("{},{elapsed},{peak}", file.len());
}
