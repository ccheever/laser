use crate::{ffi, hex};
include!(concat!(env!("S"), "/validator_original.rs"));
pub fn run(n: usize, emit: bool) {
    let mut seed = 29279u32;
    for i in 0..n {
        let mut data = match i % 6 {
            0 => vec![],
            1 => b"\r\n".to_vec(),
            2 => vec![255, 0, 192],
            3 => vec![0xe0, 0xad],
            4 => b"SPIRV-Tools v2025.1 ".to_vec(),
            _ => b"SPIRV-Tools v2025.10 ".to_vec(),
        };
        if !emit {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            for j in 0..(seed >> 16) % 19 {
                data.push(i.wrapping_add(j as usize) as u8)
            }
            if i % 13 == 0 {
                data.truncate(seed as usize % (data.len() + 1));
            }
        }
        let ok = i % 5 != 1;
        let op = if emit {
            [1, 2, 3, 5, 6, 7, 8][(i / 6) % 7]
        } else {
            7
        };
        let detail = String::from_utf8_lossy(&data);
        let bytes = if op == 7 {
            &data[..]
        } else {
            detail.as_bytes()
        };
        let expected = original(op, bytes);
        if emit {
            println!(
                "diagnostic {op} {} {}",
                hex(bytes),
                hex(expected.as_bytes())
            );
        } else {
            let mut out = [0; 256];
            let len = ffi::gb_validator_error(op, bytes, &mut out).unwrap();
            assert_eq!(&out[..len as usize], expected.as_bytes(), "{data:?}");
            assert_eq!(
                ffi::gb_spirv_open(ok, &data).unwrap(),
                probe(ok, &data),
                "{data:?} {ok}"
            );
            let words = [seed, i as u32, seed.rotate_left(19)];
            let mut wire = [0; 12];
            assert!(ffi::gb_spirv_bytes(&words, &mut wire).unwrap());
            assert_eq!(
                wire.as_slice(),
                words
                    .iter()
                    .flat_map(|w| w.to_le_bytes())
                    .collect::<Vec<_>>(),
                "{words:?}"
            );
        }
    }
    if !emit {
        println!("validator_error {n}\nspirv_probe {n}\nspirv_pipe {n}");
    }
}
