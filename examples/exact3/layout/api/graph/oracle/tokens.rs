// Opaque bytes, with no text decoding. Keep a bounded set live and
// interleave repeats, one-byte changes, empty rows and new offers.
use exact_layout::FragmentArena;
use std::io::{self, Write};

fn main() {
    let path = std::env::args_os().nth(1);
    let expected = path.map(|p| std::fs::read(p).unwrap());
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut state = 0x7d13_68e1_u32;
    let mut total = 0usize;
    for batch in 0..8192u32 {
        let arena = FragmentArena::default();
        let mut last = Vec::new();
        for i in 0..128u32 {
            let mut next = match i % 8 {
                1 | 2 => last.clone(),
                3 => vec![],
                4 => vec![batch.to_le_bytes()[0]],
                5 => vec![0, 0xff, b'\n', 0x80, b'\r', 0xc0, 0, 0xfe],
                _ => {
                    let len = [
                        1, 2, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257, 512,
                    ][usize::try_from((batch ^ (i / 8)) % 16).unwrap()];
                    (0..len)
                        .map(|_| {
                            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                            state.to_be_bytes()[0]
                        })
                        .collect()
                }
            };
            if i % 8 == 2 {
                *next.last_mut().unwrap() ^= 1;
            }
            last = next.clone();
            let id = arena.intern_break(next).0;
            if let Some(ref bytes) = expected {
                let at = total * 4;
                let want = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
                assert_eq!(id, want, "batch {batch}, offer {i}, bytes {last:?}");
            } else {
                out.write_all(&id.to_le_bytes()).unwrap();
            }
            total += 1;
        }
    }
    if let Some(bytes) = expected {
        assert_eq!(bytes.len(), total * 4);
        writeln!(out, "{total}").unwrap();
    }
}
