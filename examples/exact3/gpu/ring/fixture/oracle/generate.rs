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
    let p = exact_gpu_ring_fixture::session_new(7);
    let s = unsafe { &mut *p };
    let mut w = [0; 1024];
    let mut dst = [0; 512];
    let mut data = [0; 512];
    assert!(ffi::rf_new(&mut w, 7).unwrap());
    let mut x = 17u32;
    let mut count = 0;
    for i in 0..1_000_000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = frame(x);
        let n = b.len() as u32;
        unsafe {
            std::ptr::copy_nonoverlapping(b.as_ptr(), exact_gpu_ring_fixture::input(s, n), b.len());
        }
        let ok = exact_gpu_ring_fixture::prepare(s, i);
        assert!(ffi::rf_input(&mut w, &mut data, n).unwrap());
        let got = ffi::rf_prepare(&mut w, &b, i, false, &mut dst).unwrap();
        assert_eq!(got, ok, "input {i} {b:x?}");
        let answer = unsafe {
            std::slice::from_raw_parts(
                exact_gpu_ring_fixture::output(s),
                exact_gpu_ring_fixture::output_len(s) as usize,
            )
        };
        assert_eq!(
            answer,
            &dst[..ffi::rf_output(&w).unwrap() as usize],
            "input {i} {b:x?}"
        );
        exact_gpu_ring_fixture::finish(s, 0);
        ffi::rf_finish(&mut w, 0).unwrap();
        count += 1;
    }
    unsafe {
        exact_gpu_ring_fixture::session_free(p);
    }
    println!("{count}");
}
