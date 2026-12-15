use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));

fn seal(b: &mut Vec<u8>) {
    let h = b.iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ *x as u64).wrapping_mul(0x100000001b3)
    });
    b.extend(h.to_le_bytes());
}
fn main() {
    let mut w = vec![0; 300000];
    let mut dst = vec![0; 300000];
    let mut count = 0;
    let mut compare = |b: &[u8], mode: u32| {
        w[0] = 0;
        let err = match mode {
            0 => decode(b).err(),
            1 => Frame::decode_live(b).err(),
            _ => decode_replies(b).err(),
        };
        let code = ffi::gd_decode(&mut w, b, mode, false).unwrap();
        if let Some(e) = err {
            let n = ffi::gd_error(&mut dst, code, mode).unwrap();
            assert_eq!(
                std::str::from_utf8(&dst[..n as usize]).unwrap(),
                e.0,
                "case {count} mode {mode} input {:?}",
                &b[..b.len().min(80)]
            );
        } else {
            assert_eq!(code, 0, "case {count} mode {mode}");
            assert_eq!(ffi::gd_encode(&mut w, &mut dst, mode, false).unwrap(), 0);
            assert_eq!(&dst[..w[2] as usize], b);
        }
        count += 1;
    };
    let mut temp = vec![0; 300000];
    let mut buf = vec![0; 300000];
    let mut seed = 0x5ae47u32;
    for (mode, web, n) in [
        (0, true, 827),
        (0, false, 851),
        (2, true, 82),
        (2, false, 86),
    ] {
        for i in 0..n {
            assert_eq!(
                ffi::gd_example(&mut temp, i, mode, web).unwrap(),
                0,
                "example {i}"
            );
            assert_eq!(ffi::gd_encode(&mut temp, &mut buf, mode, web).unwrap(), 0);
            let b = buf[..temp[2] as usize].to_vec();
            if mode == 2 && web {
                assert_eq!(
                    b,
                    encode_replies(&reply_examples()[i as usize..i as usize + 1]),
                    "reply {i}"
                );
            }
            compare(&b, mode);
            for end in 0..b.len() {
                compare(&b[..end], mode);
            }
            if mode == 2 {
                for j in 0..b.len() {
                    let mut bad = b.clone();
                    bad[j] ^= 1;
                    compare(&bad, 2);
                }
            } else {
                let mut frame = decode(&b).unwrap();
                let mut live = vec![];
                frame.encode_live(&mut live);
                assert_eq!(ffi::gd_encode(&mut temp, &mut buf, 1, web).unwrap(), 0);
                assert_eq!(&buf[..temp[2] as usize], live);
                compare(&live, 1);
                compare(&live, 0);
                if !web {
                    let ranges = |c: &mut Command, which: usize, r: ByteRange| {
                        use Command::*;
                        let mut ranges = match c {
                            WriteBuffer { bytes, .. }
                            | WriteTexture(_, _, bytes, ..)
                            | WriteTextureMip(_, _, bytes, ..)
                            | CreateShaderModule(_, bytes, _) => vec![bytes],
                            CreateRenderPipeline(_, d) => {
                                let mut a = vec![&mut d.vertex_entry];
                                a.extend(d.fragment_entry.as_mut());
                                a
                            }
                            CreateComputePipeline(_, d) => vec![&mut d.entry],
                            _ => vec![],
                        };
                        for (i, x) in ranges.iter_mut().enumerate() {
                            **x = if i == which {
                                r
                            } else {
                                ByteRange {
                                    offset: 64,
                                    length: 0,
                                }
                            };
                        }
                        ranges.len()
                    };
                    frame.bytes = vec![0; 64];
                    let n = ranges(
                        &mut frame.commands[0],
                        99,
                        ByteRange {
                            offset: 64,
                            length: 0,
                        },
                    );
                    frame.encode_live(&mut live);
                    compare(&live, 1);
                    for j in 0..n {
                        for (offset, length) in
                            [(0, 65), (65, 0), (64, 1), (u32::MAX, 1), (1, u32::MAX)]
                        {
                            ranges(&mut frame.commands[0], j, ByteRange { offset, length });
                            frame.encode_live(&mut live);
                            compare(&live, 1);
                        }
                    }
                }
            }
            for _ in 0..4 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let mut bad = b[..b.len() - 8].to_vec();
                let j = seed as usize % bad.len();
                bad[j] ^= 1 << (seed >> 29);
                seal(&mut bad);
                compare(&bad, mode);
            }
        }
        assert_eq!(ffi::gd_example(&mut temp, n, mode, web).unwrap(), 12);
    }
    println!("{count} codec checks");
}
