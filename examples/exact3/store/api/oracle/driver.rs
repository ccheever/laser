// Joined after one crate's oracle in scratch. All input and output words are LE.
use std::hint::black_box;
use std::time::Instant;
fn word(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}
fn frame(out: &mut Vec<u8>, op: u32, a: u32, b: u32, x: &[u8], y: &[u8]) {
    for n in [op, a, b, x.len() as u32, y.len() as u32] {
        word(out, n);
    }
    out.extend(x);
    out.extend(y);
}
fn frames(mut input: &[u8]) -> impl Iterator<Item = (u32, u32, u32, &[u8], &[u8])> {
    std::iter::from_fn(move || {
        if input.is_empty() {
            return None;
        }
        let get = |i: usize| u32::from_le_bytes(input[i..i + 4].try_into().unwrap());
        let (op, a, b, m, n) = (get(0), get(4), get(8), get(12) as usize, get(16) as usize);
        let x = &input[20..20 + m];
        let y = &input[20 + m..20 + m + n];
        input = &input[20 + m + n..];
        Some((op, a, b, x, y))
    })
}
fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed >> 8
}
#[repr(C)]
struct Input(*const u8, u32);
#[repr(C)]
struct Loan(*mut u8, u32);
extern "C" {
    #[link_name = "laser_PREFIX_replay"]
    fn native(input: Input, output: Loan, work: Loan, result: *mut u32) -> u32;
}
#[cfg(harvest)]
fn main() {
    let input = cases(false);
    let mut output = vec![];
    replay(&input, &mut output);
    std::fs::write("PREFIX.in", &input).unwrap();
    std::fs::write("PREFIX.out", &output).unwrap();
    println!(
        "PREFIX {} frames {} output bytes",
        frames(&input).count(),
        output.len()
    );
}
#[cfg(not(harvest))]
fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    let bench = !arg.is_empty();
    let input = cases(bench);
    let mut output = Vec::new();
    let mut buf = vec![0u8; CAP];
    let mut scratch = vec![0u8; WORK];
    let mut n = 0;
    let start = Instant::now();
    for _ in 0..if bench { ROUNDS } else { 1 } {
        if arg != "k" {
            output.clear();
            replay(black_box(&input), &mut output);
            black_box(&output);
        }
        if arg != "rust" {
            assert_eq!(
                unsafe {
                    native(
                        Input(black_box(input.as_ptr()), input.len() as u32),
                        Loan(buf.as_mut_ptr(), CAP as u32),
                        Loan(scratch.as_mut_ptr(), WORK as u32),
                        &mut n,
                    )
                },
                0
            );
            assert!(n > 0 && n <= CAP as u32);
            black_box(&buf[..n as usize]);
        }
    }
    let ns = start.elapsed().as_nanos();
    let actual = &buf[..n as usize];
    if !bench {
        if output != actual {
            let i = actual
                .iter()
                .zip(&output)
                .position(|(a, b)| a != b)
                .unwrap_or(n.min(output.len() as u32) as usize);
            panic!(
                "byte {i} actual {} {:?}, expected {} {:?}",
                n,
                &actual[i..(i + 24).min(actual.len())],
                output.len(),
                &output[i..(i + 24).min(output.len())]
            );
        }
        std::fs::write("PREFIX.in", &input).unwrap();
        std::fs::write("PREFIX.out", &output).unwrap();
        println!(
            "PREFIX {} frames {} output bytes",
            frames(&input).count(),
            n
        );
    } else {
        let bytes = if arg == "rust" { &output[..] } else { actual };
        let digest = bytes
            .iter()
            .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(*b as u64));
        println!("{ns} {digest} {}", frames(&input).count());
    }
}
