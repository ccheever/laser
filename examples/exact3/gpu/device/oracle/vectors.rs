// Inputs come from probes. Only the unchanged debug library produces oracle answers.
use exact_gpu_device::*;
mod boundary;
mod reduce;
use std::io::{BufWriter, Read, Write};
fn u(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn push(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes());
}
fn life(b: &[u8]) -> Vec<u8> {
    use Event::*;
    let bits = u(b, 0);
    let mut l = Lifecycle::new(u(b, 16));
    let size = Size {
        width: u(b, 4),
        height: u(b, 8),
    };
    for (i, e) in [Attach(size, Scalar(u(b, 12))), Rest, Hide, Interrupt, Lose]
        .into_iter()
        .enumerate()
    {
        if bits & (1 << i) != 0 {
            l.apply(e).unwrap();
        }
    }
    let z = Size {
        width: u(b, 24),
        height: u(b, 28),
    };
    let q = Scalar(u(b, 32));
    let event = [
        Attach(z, q),
        Resize(z, q),
        Rest,
        Wake,
        Hide,
        Show,
        Interrupt,
        Restore,
        Lose,
        Recover,
        Capture,
        Detach,
    ][u(b, 20) as usize];
    let answer = l.apply(event);
    let a = l.state();
    let (z, q) = a.attached.unwrap_or((
        Size {
            width: 0,
            height: 0,
        },
        Scalar(0),
    ));
    let bits = a.attached.is_some() as u32
        + 2 * a.resting as u32
        + 4 * a.hidden as u32
        + 8 * a.interrupted as u32
        + 16 * a.lost as u32;
    let mut out = [bits, z.width, z.height, q.0, l.generation()]
        .map(u32::to_le_bytes)
        .concat();
    match answer {
        Ok(v) => push(
            &mut out,
            [
                Action::Configure { size: z, scale: q },
                Action::None,
                Action::Capture,
                Action::DropResources,
                Action::Rebuild {
                    generation: l.generation(),
                },
            ]
            .iter()
            .position(|x| *x == v)
            .unwrap() as u32,
        ),
        Err(s) => {
            push(&mut out, 5);
            out.extend(s.as_bytes());
        }
    }
    out
}
fn validate_trace(b: &[u8], native: bool) -> Vec<u8> {
    let mut t = ResourceTable::new(u(b, 0), Capabilities(u(b, 4)));
    if u(b, 8) != 0 {
        t = t.with_adapter(AdapterIdentity {
            backend: u(b, 12),
            vendor: u(b, 16),
            device: u(b, 20),
        });
    }
    let mut p = 28;
    for _ in 0..u(b, 24) {
        t.attach(SurfaceId(u(b, p)));
        p += 4;
    }
    let n = u(b, p);
    p += 4;
    let mut out = vec![];
    for i in 0..=n {
        let end = p + 4 + u(b, p) as usize;
        let f = decode(&b[p + 4..end]).unwrap();
        p = end;
        let a = if native {
            validate_native(&f, &t, |_, _| Ok(()))
        } else {
            validate(&f, &t)
        };
        let whole = if native {
            validate_native_whole(&f, &t, |_, _| Ok(()))
        } else {
            validate_whole(&f, &t)
        };
        assert_eq!(a, whole);
        assert_eq!(
            whole.as_ref().map(|d| d.entries_kept()).unwrap_or_default(),
            0
        );
        match a {
            Ok(d) => {
                push(&mut out, u32::MAX);
                out.extend(d.entries_visited().to_le_bytes());
                out.extend(d.entries_kept().to_le_bytes());
                t.commit(d);
            }
            Err(e) => {
                assert_eq!(i, n);
                push(&mut out, e.command_index);
                out.extend(e.reason.as_bytes());
            }
        }
    }
    out
}
fn main() {
    let mut f = std::fs::File::open(concat!(env!("S"), "/inputs")).unwrap();
    let mut vectors =
        BufWriter::new(std::fs::File::create(concat!(env!("S"), "/vectors")).unwrap());
    let mut index =
        BufWriter::new(std::fs::File::create(concat!(env!("S"), "/cases.tsv")).unwrap());
    let mut seen = std::collections::HashMap::new();
    let mut totals = [0; 8];
    let mut emit = |kind: u8, name: &str, b: Vec<u8>| {
        let next = seen.len();
        let k = (kind, b);
        let id = *seen.get(&k).unwrap_or(&next);
        writeln!(index, "{name}\t{kind}\t{id}").unwrap();
        if id != next {
            return;
        }
        let b = &k.1;
        let answer = match kind {
            0 | 1 | 2 => {
                let encoded = match kind {
                    0 => decode(b).map(|f| encode(&f)),
                    1 => Frame::decode_live(b).map(|f| {
                        let mut x = vec![];
                        f.encode_live(&mut x);
                        x
                    }),
                    _ => decode_replies(b).map(|r| encode_replies(&r)),
                };
                match encoded {
                    Ok(x) => {
                        assert_eq!(x, *b);
                        vec![]
                    }
                    Err(e) => e.0.as_bytes().to_vec(),
                }
            }
            3 | 7 => validate_trace(b, kind == 7),
            4 => life(b),
            5 => {
                use Format::*;
                let f = [
                    Rgba8Unorm,
                    Rgba8UnormSrgb,
                    Bgra8Unorm,
                    Bgra8UnormSrgb,
                    Depth32Float,
                    R8Unorm,
                    Rgba16Float,
                    Rg16Float,
                    R32Uint,
                    R32Float,
                    Astc4x4Unorm,
                    Astc4x4UnormSrgb,
                    Astc8x8Unorm,
                    Astc8x8UnormSrgb,
                    Bc7RgbaUnorm,
                    Bc7RgbaUnormSrgb,
                ][u(b, 0) as usize];
                let n = u(b, 4);
                let mut a = [
                    f.block_size().0,
                    f.bytes_per_block(),
                    f.bytes_per_pixel(),
                    f.required_capability().map_or(u32::MAX, |x| x as u32),
                    f.block_rows(n),
                ]
                .map(u32::to_le_bytes)
                .concat();
                a.extend(f.row_bytes(n).to_le_bytes());
                a
            }
            _ => unreachable!(),
        };
        if kind == 3 && 12 + b.len() + answer.len() > 10000 {
            reduce::write(id, b, &answer);
        }
        totals[kind as usize] += 1;
        for v in [kind as u32, b.len() as u32, answer.len() as u32] {
            vectors.write_all(&v.to_le_bytes()).unwrap();
        }
        vectors.write_all(b).unwrap();
        vectors.write_all(&answer).unwrap();
        seen.insert(k, id);
    };
    let mut h = [0; 2];
    while f.read_exact(&mut h).is_ok() {
        let mut name = vec![0; h[1] as usize];
        f.read_exact(&mut name).unwrap();
        let mut size = [0; 4];
        f.read_exact(&mut size).unwrap();
        let mut b = vec![0; u32::from_le_bytes(size) as usize];
        f.read_exact(&mut b).unwrap();
        emit(h[0], std::str::from_utf8(&name).unwrap(), b);
    }
    let mut seed = 0x5ae47u32;
    for i in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = if i < 160 {
            [0, 1, 2, 4, 5, 8, 9, u32::MAX, 3, 7][i / 16]
        } else {
            seed
        };
        emit(
            5,
            "geometry",
            [(i % 16) as u32, n].map(u32::to_le_bytes).concat(),
        );
        emit(
            4,
            "event",
            [
                (seed >> 12) % 32 | 1,
                8,
                8,
                1065353216,
                u32::MAX,
                i as u32 % 12,
                1,
                1,
                seed,
            ]
            .map(u32::to_le_bytes)
            .concat(),
        );
        let h = Handle::new(seed, 1);
        let mut b = [1u32, 0, 0, 0, 0, 0, 0, 1].map(u32::to_le_bytes).concat();
        for c in [
            Command::CreateBuffer(
                h,
                BufferDesc {
                    size: 1024,
                    usage: BufferUsage::COPY_DST,
                },
            ),
            Command::WriteBuffer {
                buffer: h,
                offset: if i < 4 {
                    [0, 1020, 1024, u64::MAX - 3][i]
                } else {
                    (seed % 1536) as u64
                },
                bytes: ByteRange {
                    offset: 0,
                    length: 4,
                },
            },
        ] {
            let bytes = encode(&Frame {
                commands: vec![c],
                bytes: vec![1, 2, 3, 4],
            });
            push(&mut b, bytes.len() as u32);
            b.extend(bytes);
        }
        emit(3, "random_write", b);
    }
    boundary::cases(&mut emit);
    println!("distinct vectors by kind {totals:?}");
}
