// Seeded mutations at the public wire boundary, including payload edits
// with a repaired checksum so the decoder must inspect the commands.
mod k {
    include!(env!("GF_ABI"));
}
use exact_gpu_device::*;
fn main() {
    let frame = exact_gpu_web_fixture::scene(1);
    let bytes = encode(&frame);
    let read = encode(&Frame {
        bytes: vec![],
        commands: vec![Command::ReadTexture {
            texture: Handle::new(7, 1),
            into: 2,
        }],
    });
    let mut storage = vec![0; 32768];
    let mut seed = 17u64;
    let (mut accepted, mut refused) = (0, 0);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut v = if i % 256 == 0 {
            bytes.clone()
        } else {
            read.clone()
        };
        let end = v.len() - 8;
        let p = ((seed >> 32) as usize) % end;
        match i % 8 {
            0 => v.truncate(p),
            1 => v[p] ^= (seed >> 8) as u8,
            2 => v[16] = (i >> 3) as u8,
            3 => v[20..28].copy_from_slice(&seed.to_le_bytes()),
            4 => v[28..36].copy_from_slice(&seed.to_le_bytes()),
            5 => v[36..44].copy_from_slice(&seed.to_le_bytes()),
            6 => v[p] = 0,
            _ => v[p] = 255,
        }
        if i % 8 >= 2 {
            let h = v[..end].iter().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
            });
            v[end..].copy_from_slice(&h.to_le_bytes());
        }
        let job = k::gm_decode_quad(&v, &mut storage).unwrap();
        let mut state = [0; 112];
        k::gm_wire_start(v.len() as u64, &mut state).unwrap();
        for page in v.chunks(1 + (i % 73)) {
            k::gm_wire_page(page, &mut state).unwrap();
        }
        let streamed = k::gm_wire_finish(&state, true).unwrap();
        match decode(&v) {
            Ok(f) => {
                accepted += 1;
                assert_eq!(
                    (streamed.action, streamed.left),
                    (1, job.left),
                    "case {i} {v:?}"
                );
                assert_eq!(job.action, 1, "case {i} {v:?}");
                assert_eq!(
                    job.left,
                    f.commands
                        .iter()
                        .filter(|c| matches!(c, Command::ReadTexture { .. }))
                        .count() as u64,
                    "case {i} {v:?}"
                );
            }
            Err(error) => {
                refused += 1;
                assert!(streamed.action > 100, "case {i} {v:?}");
                assert!(job.action > 100 && job.action != 110, "case {i} {v:?}");
                assert_eq!(streamed.action, job.action, "case {i} {v:?}");
                let mut message = [0; 128];
                let n = k::gm_wire_reason(streamed.action, &mut message).unwrap() as usize;
                assert_eq!(&message[..n], error.0.as_bytes(), "case {i} {v:?}");
            }
        }
    }
    println!("{accepted} {refused}");
}
