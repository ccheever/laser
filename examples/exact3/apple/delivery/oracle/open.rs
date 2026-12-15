// Link this program once to stock and once to the mixed host. No direct
// binding calls here. Each invocation selects exactly one public entry.
use exact_apple_delivery::*;
use std::io::{BufReader, BufWriter, Read, Write};
use std::{fs::File, ptr};

fn main() {
    let entry = std::env::args().nth(1).unwrap();
    let mode = std::env::args().nth(2).unwrap();
    let path = format!("open-{entry}.bin");
    let mut save = (mode == "save").then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut load = (mode == "check").then(|| BufReader::new(File::open(&path).unwrap()));
    let count = if mode == "edge" { 4 } else { 1_000_000 };
    let mut seed = 71827u64;
    let mut expected = Vec::new();
    for i in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bytes = seed.to_le_bytes();
        // A nonempty config always begins with an invalid JSON byte.
        // No path can ask the stock host to create a store.
        let mut config = [0xff; 9];
        config[1..].copy_from_slice(&bytes);
        let n = match i % 8 { 0 | 1 => 0, _ => 1 + (seed as usize % 9) };
        let p = if i % 8 == 0 || i % 8 == 2 { ptr::null() } else { config.as_ptr() };
        unsafe {
            let h = match entry.as_str() {
                "open" => exact_delivery_open(p, n),
                "prior" => exact_delivery_open_with_prior(p, n, seed),
                "bootstrap" => exact_delivery_open_bootstrap(
                    p, n, bytes.as_ptr(), i % 9, b"dir".as_ptr(), 3, ptr::null(), 1, seed),
                _ => unreachable!(),
            };
            assert!(!h.is_null());
            let mut len = 0;
            let data = exact_delivery_error(h, &mut len);
            assert!(!data.is_null() && len > 0);
            let actual = std::slice::from_raw_parts(data, len);
            if let Some(out) = &mut save {
                out.write_all(&u32::try_from(len).unwrap().to_le_bytes()).unwrap();
                out.write_all(actual).unwrap();
            } else if let Some(input) = &mut load {
                let mut size = [0; 4];
                input.read_exact(&mut size).unwrap();
                expected.resize(u32::from_le_bytes(size) as usize, 0);
                input.read_exact(&mut expected).unwrap();
                assert_eq!(actual, expected, "{entry} case {i} seed {seed} null {} n {n}", p.is_null());
            } else {
                println!("{actual:?}");
            }
            exact_delivery_close(h);
        }
    }
    if let Some(mut out) = save { out.flush().unwrap() }
    if let Some(mut input) = load { assert_eq!(input.read(&mut [0]).unwrap(), 0) }
    println!("{count}");
}
