//! The metered build runs separately, with the same call paths.
#[cfg(meter)]
mod memory;
#[allow(dead_code)]
mod reference {
    include!(concat!(env!("TMPDIR"), "/stream.rs"));
}
use exact_text::grapheme::{boundaries, GraphemeState};
use std::hint::black_box;
use std::time::Instant;

fn rust_scan(bytes: &[u8], dst: &mut [u32]) -> i64 {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let mut n = 0;
    let mut state = GraphemeState::default();
    if text.is_ascii() {
        for i in 0..bytes.len() {
            if i > 0 && bytes[i] == b'\n' && bytes[i - 1] == b'\r' {
                continue;
            }
            if n == dst.len() {
                return -2;
            }
            dst[n] = i as u32;
            n += 1;
        }
    } else {
        for (i, ch) in text.char_indices() {
            if state.advance(ch) {
                if n == dst.len() {
                    return -2;
                }
                dst[n] = i as u32;
                n += 1;
            }
        }
    }
    if n == dst.len() {
        return -2;
    }
    dst[n] = bytes.len() as u32;
    (n + 1) as i64
}

fn k_scan(bytes: &[u8], dst: &mut [u32]) -> i64 {
    engine_k::te_grapheme_boundaries(bytes, dst).unwrap()
}

fn k_allocated(text: &str) -> Vec<usize> {
    let mut dst = vec![0; text.len() + 1];
    let n = k_scan(text.as_bytes(), &mut dst);
    dst[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&x| x as usize)
        .collect()
}

fn k_line(bytes: &[u8], dst: &mut [u32]) -> i64 {
    engine_k::te_linebreak_boundaries(bytes, dst).unwrap()
}

fn k_line_allocated(text: &str) -> Vec<usize> {
    let mut dst = vec![0; text.len() + 1];
    let n = k_line(text.as_bytes(), &mut dst);
    dst[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&x| x as usize)
        .collect()
}

fn measure(mut f: impl FnMut(), repeats: usize) -> usize {
    #[cfg(meter)]
    {
        let _ = repeats;
        memory::peak(f)
    }
    #[cfg(not(meter))]
    {
        let start = Instant::now();
        for _ in 0..repeats {
            f();
        }
        start.elapsed().as_nanos() as usize
    }
}

fn samples(name: &str, mut f: impl FnMut(bool) -> usize) {
    for i in 0..24 {
        let mut row = [0; 3];
        let order = if i % 2 == 0 { [0, 1, 2] } else { [2, 1, 0] };
        for arm in order {
            row[arm] = f(arm == 1);
        }
        if i >= 3 {
            println!("{name},{},{},{},{}", i - 3, row[0], row[1], row[2]);
        }
    }
}

fn main() {
    let corpus = std::fs::read_to_string(concat!(
        env!("LANE_ROOT"),
        "/rust/text/engine/tests/breaks.txt"
    ))
    .unwrap();
    let texts: Vec<_> = corpus
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with(['#', '@', '=']))
        .collect();
    assert_eq!(texts.len(), 271);
    let ascii = "x".repeat(255) + "\r\n";
    for (case, inputs, repeats) in [("corpus", texts, 4), ("ascii", vec![ascii.as_str()], 12000)] {
        let max = inputs.iter().map(|s| s.len()).max().unwrap() + 1;
        let mut buf = vec![0; max];
        for text in &inputs {
            let expected = exact_text::linebreak::boundaries(text);
            assert_eq!(k_line_allocated(text), expected);
            let n = reference::scan(text.as_bytes(), &mut buf);
            assert_eq!(n as usize, expected.len());
            assert!(buf[..n as usize].iter().map(|&x| x as usize).eq(expected));
            let expected = boundaries(text);
            assert_eq!(k_allocated(text), expected);
            let n = rust_scan(text.as_bytes(), &mut buf);
            assert_eq!(n as usize, expected.len());
            assert!(buf[..n as usize].iter().map(|&x| x as usize).eq(expected));
        }
        samples(&format!("{case}_line_scan"), |k| {
            let scan = if k { k_line } else { reference::scan };
            measure(
                || {
                    for s in &inputs {
                        let n = scan(black_box(s.as_bytes()), black_box(&mut buf));
                        black_box(&buf[..n as usize]);
                    }
                },
                repeats,
            )
        });
        samples(&format!("{case}_line_allocated"), |k| {
            let produce = if k {
                k_line_allocated
            } else {
                exact_text::linebreak::boundaries
            };
            measure(
                || {
                    for s in &inputs {
                        black_box(produce(black_box(s)));
                    }
                },
                repeats,
            )
        });
        samples(&format!("{case}_scan"), |k| {
            let scan = if k { k_scan } else { rust_scan };
            measure(
                || {
                    for s in &inputs {
                        let n = scan(black_box(s.as_bytes()), black_box(&mut buf));
                        black_box(&buf[..n as usize]);
                    }
                },
                repeats,
            )
        });
        samples(&format!("{case}_allocated"), |k| {
            let produce = if k { k_allocated } else { boundaries };
            measure(
                || {
                    for s in &inputs {
                        black_box(produce(black_box(s)));
                    }
                },
                repeats,
            )
        });
    }
}
