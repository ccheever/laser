// Same dependency instances on both sides, distinct painter crates. Every
// compared operation uses the public API. Raw bytes additionally exercise
// the K image-source boundary that Rust expresses as &str.
use exact_canvas::list::Op;
use exact_canvas_painter::{self as stock, CanvasError, Context, Image};
use exact_gpu_painter::*;
use k_painter as port;
use std::fmt::{Debug, Display};

include!("trace.rs");
#[allow(dead_code)]
mod abi {
    include!(concat!(env!("S"), "/abi/engine.rs"));
}

fn next(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 32) as u32
}
fn push(list: &mut Vec<u8>, code: u32, args: &[f64]) {
    list.extend(code.to_le_bytes());
    list.extend((args.len() as u32).to_le_bytes());
    for x in args {
        list.extend(x.to_le_bytes());
    }
}
fn recording(i: u32, s: &mut u64) -> Vec<u8> {
    let mut b = b"EC2D\x01\0\0\0".to_vec();
    let code = (i / 16) % 256;
    let id = next(s) % 12;
    let x = (next(s) % 32) as f64 - 12.;
    let y = (next(s) % 31) as f64 - 9.;
    let z = (next(s) % 255) as f64;
    let depth = next(s) % 7;
    let rect = [x, y, z / 16., 4.];
    match i % 16 {
        0 | 1 => {
            let n = Op::from_code(code)
                .and_then(|op| op.arity())
                .unwrap_or((next(s) % 10) as usize);
            let mut v = vec![0.; n];
            for t in &mut v {
                *t = match next(s) % 9 {
                    0 => -0.,
                    1 => 0.,
                    2 => 1.,
                    3 => f64::NAN,
                    4 => f64::INFINITY,
                    5 => -1.,
                    6 => id as f64,
                    7 => z,
                    _ => x,
                };
            }
            if i % 16 == 1 {
                v.push(y)
            }
            push(&mut b, code, &v);
        }
        2 => {
            for _ in 0..depth {
                push(&mut b, 1, &[]);
            }
            push(&mut b, 10, &[z, 3., 5., 0.5]);
            push(&mut b, 53, &rect);
            for _ in 0..=depth {
                push(&mut b, 2, &[])
            }
        }
        3 => {
            for _ in 0..depth {
                push(&mut b, 41, &[x, y]);
                push(&mut b, 42, &[y, z]);
            }
            push(&mut b, 52, &[f64::from(id % 3)]);
            push(&mut b, 53, &rect);
        }
        4 => {
            push(&mut b, 30, &[id as f64, x, y, z, 1.]);
            for _ in 0..depth {
                push(
                    &mut b,
                    32,
                    &[id as f64, f64::from(next(s) % 10) / 8., z, 3., 4., 1.],
                );
            }
            push(&mut b, 11, &[id as f64]);
            push(&mut b, 53, &rect);
        }
        5 => {
            push(
                &mut b,
                70,
                &[id as f64, 0., 9., 10., 13., 55296., 1114112., x, z],
            );
            push(&mut b, 34, &[2., id as f64, f64::from(depth)]);
        }
        6 => {
            let n = (next(s) % 48) as usize;
            for _ in 0..n {
                b.push(next(s) as u8)
            }
            if depth % 2 == 0 {
                b.truncate((id as usize).min(b.len()))
            }
        }
        7 => {
            push(&mut b, 53, &rect);
            let p = (next(s) as usize) % b.len();
            b[p] ^= 1 << (next(s) % 8);
        }
        8 => {
            push(&mut b, code, &[]);
            b[12..16].copy_from_slice(
                &[u32::MAX, 0x20000000, 1, next(s)][(id % 4) as usize].to_le_bytes(),
            );
            b[0] ^= depth as u8;
        }
        9 => {
            push(&mut b, 72, &[x, y, 1., 1., next(s) as f64]);
            if depth == 0 {
                push(&mut b, 72, &[x, y, 0., 0.])
            }
        }
        10 => {
            push(&mut b, 14, &[z / 32.]);
            push(&mut b, 15, &[(id % 4) as f64]);
            push(&mut b, 54, &rect);
        }
        11 => {
            push(&mut b, 18, &vec![x; depth as usize]);
            push(&mut b, 55, &rect);
        }
        12 => {
            push(&mut b, 4, &[x, y, 0., 1., 3., 4.]);
            push(&mut b, 55, &rect);
        }
        13 => {
            push(&mut b, 41, &[x, y]);
            push(&mut b, 43, &[x, z, y, x]);
            push(&mut b, 50, &[(id % 2) as f64]);
        }
        14 => {
            push(&mut b, 21, &[(next(s) % 28) as f64]);
            push(&mut b, 20, &[z / 255.]);
            push(&mut b, 53, &rect);
        }
        _ => {
            for _ in 0..depth {
                push(&mut b, 1, &[])
            }
            push(&mut b, 3, &[]);
            push(&mut b, 53, &rect);
            let n = (next(s) as usize) % (b.len() + 1);
            b.truncate(n);
        }
    }
    b
}
fn summary<E: Debug + Display>(r: Result<PaintList, E>) -> Result<(usize, u64), String> {
    r.map(|p| (p.0.len(), cp_trace::signature(&p)))
        .map_err(|e| format!("{e:?} {e}"))
}
fn image_error<E: Debug + Display>(r: Result<(), E>) -> Option<String> {
    r.err().map(|e| format!("{e:?} {e}"))
}
fn main() {
    let mut seed = 0xbd272dc587ab4123;
    let mut counts = [0u64; 6];
    for i in 0..1_000_000u32 {
        let size = [1 + i % 17, 1 + (i / 17) % 13];
        let bytes = recording(i, &mut seed);
        let lists = [bytes.as_slice()];
        let a = summary(stock::canvas_list(&lists, size));
        let b = summary(port::canvas_list(&lists, size));
        assert_eq!(a, b, "canvas_list {i} {size:?} {bytes:02x?}");
        counts[0] += 1;
        counts[1] += u64::from(a.is_err());
        let mut rust = Context::new(size).unwrap();
        let mut k = port::Context::new(size).unwrap();
        let mut prefix = b"EC2D\x01\0\0\0".to_vec();
        push(&mut prefix, 1, &[]);
        push(&mut prefix, 20, &[(i % 256) as f64 / 255.]);
        let lists = [prefix.as_slice(), bytes.as_slice()];
        let a = summary(rust.translate(&lists));
        let b = summary(k.translate(&lists));
        assert_eq!(a, b, "translate {i} {size:?} {lists:02x?}");
        counts[2] += 1;
        counts[3] += u64::from(a.is_err());
        let mut name = format!(
            "{i}{}",
            char::from_u32(next(&mut seed) % 0x110000).unwrap_or('\u{fffd}')
        );
        name.push((i % 128) as u8 as char);
        name.push_str("\"\\'\u{301}");
        if i == 0 {
            name.clear()
        }
        let w = if i % 23 == 0 { 0 } else { 1 };
        let h = if i % 29 == 0 { u32::MAX } else { 1 };
        for _ in 0..2 {
            let a = image_error(rust.add_image(
                &name,
                Image {
                    width: w,
                    height: h,
                    pixels: vec![[1; 4]],
                },
            ));
            let b = image_error(k.add_image(
                &name,
                port::Image {
                    width: w,
                    height: h,
                    pixels: vec![[1; 4]],
                },
            ));
            assert_eq!(a, b, "add_image {i} {name:?}");
        }
        counts[4] += 1;
        let mut raw = name.into_bytes();
        raw.extend(next(&mut seed).to_le_bytes());
        let mut loan = [0; 512];
        assert_eq!(abi::cp_new(&mut loan, 1, 1, false).unwrap(), 0);
        let r = abi::cp_add_image(&mut loan, &raw, 1, 1, 1, 0).unwrap();
        let valid = std::str::from_utf8(&raw).is_ok();
        assert_eq!(r, if valid { 0 } else { 33 }, "UTF-8 {i} {raw:02x?}");
        counts[5] += u64::from(!valid);
    }
    println!(
        "{} {} {} {} {} {}",
        counts[0], counts[1], counts[2], counts[3], counts[4], counts[5]
    );
}
