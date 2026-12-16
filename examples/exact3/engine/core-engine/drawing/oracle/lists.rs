// Feed the same marked prefix and byte stream to both implementations.
// A malformed record may still leave object IDs behind.
use exact_canvas::list::{check, Op};

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed >> 16
}

fn main() {
    let mut seed = 984297;
    let mut errors = 0;
    let mut bytes = Vec::new();
    for i in 0..1_000_000 {
        bytes.clear();
        bytes.extend_from_slice(b"EC2D\x01\0\0\0");
        if i % 3 == 0 {
            for word in [30u32, 5] {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
            for x in [7f64, 0., 0., 1., 1.] {
                bytes.extend_from_slice(&x.to_le_bytes());
            }
        }
        let code = if i % 13 == 0 {
            (i / 13) % 256
        } else {
            (next(&mut seed) % 80) as u32
        };
        let arity = Op::from_code(code).and_then(Op::arity);
        let n = if i % 11 == 0 { None } else { arity }
            .unwrap_or_else(|| (next(&mut seed) % 14) as usize);
        bytes.extend_from_slice(&code.to_le_bytes());
        bytes.extend_from_slice(&(n as u32).to_le_bytes());
        for _ in 0..n {
            let x = match next(&mut seed) % 32 {
                0 => f64::NAN,
                1 => f64::INFINITY,
                2 => f64::NEG_INFINITY,
                3 => -0.,
                4 => 0.5,
                5 => 4294967296.,
                6 => -1.,
                7 => 7.,
                v => (v % 4) as f64,
            };
            bytes.extend_from_slice(&x.to_le_bytes());
        }
        match next(&mut seed) % 16 {
            0 => bytes[0] ^= 1,
            1 => bytes[4] ^= 1,
            2 | 3 => bytes.truncate(next(&mut seed) as usize % bytes.len()),
            4 => bytes.extend_from_slice(&[0; 7]),
            5 => bytes[12..16].fill(255),
            _ => {}
        }
        let mut ids = [1u32; 8];
        let initial = i % 2;
        let mut expected = ids[..initial as usize].to_vec();
        let wanted = check(&bytes, &mut expected).map_err(|e| e.0);
        let mut msg = [0; 1024];
        let mut meta = [0; 2];
        let result = draw_deps::canvas_index(
            &bytes,
            true,
            &mut ids,
            initial,
            &mut [],
            &mut msg,
            &mut meta,
        )
        .unwrap();
        let got = if result & 0x80000000 == 0 {
            Ok(result as u32 as usize)
        } else {
            errors += 1;
            Err(String::from_utf8(msg[..meta[1] as usize].to_vec()).unwrap())
        };
        assert_eq!(got, wanted, "case {i} {bytes:?}");
        assert_eq!(
            &ids[..(result >> 32) as usize],
            expected,
            "case {i} {bytes:?}"
        );
    }
    println!("1000000 {errors}");
}
