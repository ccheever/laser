use exact_gpu_device::*;
include!(concat!(env!("K_ABI"), "/port.rs"));

fn change(b: &mut Vec<u8>, seed: u32, tag: usize) {
    let p = seed as usize;
    let n = b.len() - 8;
    match (p >> 8) % 10 {
        0 => b.truncate(p % b.len()),
        1 => b[p % n] ^= 1,
        2..=6 => {
            match (p >> 8) % 10 {
                2 => b[tag..tag + 4].copy_from_slice(&((p & 255) as u32).to_le_bytes()),
                3 => b[8..16].fill(255),
                4 => b[n - 1] = 255,
                5 => b[p % n] ^= (seed >> 16) as u8,
                _ => b.truncate(8 + p % n),
            }
            let end = b.len() - 8;
            let hash = b[..end].iter().fold(0xcbf29ce484222325u64, |v, &x| {
                (v ^ x as u64).wrapping_mul(0x100000001b3)
            });
            b[end..].copy_from_slice(&hash.to_le_bytes());
        }
        _ => (),
    }
}
fn frame(x: u32) -> Vec<u8> {
    let mut commands = vec![Command::CreateBuffer(
        Handle::new(x, 7),
        BufferDesc {
            size: ((x >> 4) % 255) as u64,
            usage: BufferUsage::COPY_DST,
        },
    )];
    let n = x % 53;
    if x & 1 == 0 {
        commands.push(Command::WriteBuffer {
            buffer: Handle::new(x, (x >> 27) % 9),
            offset: (x % 8) as u64,
            bytes: ByteRange {
                offset: 0,
                length: n,
            },
        });
    }
    let mut b = encode(&Frame {
        commands,
        bytes: vec![x as u8; n as usize],
    });
    change(&mut b, x, 16);
    b
}
fn main() {
    let replies = reply_examples();
    let mut w = [0; 4096];
    let mut dst = [0; 4096];
    let mut x = 17u32;
    let mut count = 0;
    for i in 0..1_000_000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = frame(x);
        let got = ffi::wb_submit(&[0; 5], &mut w, &b, 7, false).unwrap();
        match decode(&b) {
            Ok(f) => {
                assert_eq!(got, 0, "input {i} {b:x?}");
                assert_eq!(ffi::gd_encode(&mut w, &mut dst, 0, false).unwrap(), 0);
                assert_eq!(encode(&f), dst[..w[2] as usize], "input {i} {b:x?}");
            }
            Err(e) => {
                assert_ne!(got, 0, "input {i} {b:x?}");
                let n = ffi::wb_refusal(got, &mut dst).unwrap();
                assert_eq!(
                    format!("frame refused: {}; fix: send a complete encoded frame", e.0)
                        .as_bytes(),
                    &dst[..n as usize],
                    "input {i} {b:x?}"
                );
            }
        }
        let mut r = replies[x as usize % replies.len()].clone();
        r.submission = SubmissionId(x as u64);
        if i % 31 == 0 {
            r.body = ReplyBody::Refused(Refusal {
                command_index: x,
                reason: "λ\0\n".to_string(),
            });
        }
        let mut b = encode_replies(&[r]);
        change(&mut b, x, 28);
        w[0] = 0;
        let got = ffi::wb_replies(&mut w, &b).unwrap();
        match decode_replies(&b) {
            Ok(v) => {
                assert_eq!(got, 0, "input {i} {b:x?}");
                let web = ffi::wb_poll(&mut w, &mut dst).unwrap();
                if v.iter()
                    .any(|r| matches!(r.body, ReplyBody::PresentSkipped { .. }))
                {
                    assert_eq!(web, 168, "native-only input {i} {b:x?}");
                } else {
                    assert_eq!(web, 0, "web input {i} {b:x?}");
                }
                assert_eq!(
                    ffi::gd_encode(&mut w, &mut dst, 2, false).unwrap(),
                    0,
                    "input {i} {b:x?}"
                );
                assert_eq!(encode_replies(&v), dst[..w[2] as usize], "input {i} {b:x?}");
            }
            Err(e) => {
                assert_ne!(got, 0, "input {i} {b:x?}");
                let n = ffi::gd_error(&mut dst, got, 2).unwrap();
                assert_eq!(e.0.as_bytes(), &dst[..n as usize], "input {i} {b:x?}");
            }
        }
        count += 1;
    }
    println!("{count}");
}
