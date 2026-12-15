// Compile this file twice. Stock sees the unmodified pinned pool module
// and Exact3's original reader. The executable sees the Cargo adapters.
#![allow(dead_code, unused_imports)]
extern crate alloc;
#[cfg(stock)]
use exact_plan::bytes;
use exact_plan::PlanError;
#[cfg(not(stock))]
mod bytes;
#[cfg(stock)]
#[path = "pinned.rs"]
mod pool;
#[cfg(not(stock))]
mod pool;

pub fn decode(
    input: &'static [u8],
    lent: bool,
    nonempty: bool,
) -> (usize, Result<Vec<String>, PlanError>) {
    let mut r = bytes::Reader::new(input);
    let loan = lent.then_some(input);
    let result = if nonempty {
        pool::Strings::decode_nonempty(&mut r, input, loan)
    } else {
        pool::Strings::decode(&mut r, input, loan)
    };
    (
        r.position(),
        result.map(|s| s.iter().map(str::to_owned).collect()),
    )
}

pub fn string(input: &[u8]) -> (usize, Result<String, PlanError>) {
    let mut r = bytes::Reader::new(input);
    let result = r.string();
    (r.position(), result)
}

#[cfg(not(stock))]
fn main() {
    static DATA: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let mut state = 0x9dda_028e_a5c4_46b7u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32
    };
    let fragments: &[&[u8]] = &[
        b"",
        b"\x00",
        b"a\r\nb",
        b"\x7f",
        b"\xc0\x80",
        b"\xed\xa0\x80",
        b"\xf4\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80",
        b"\xff",
        "界".as_bytes(),
        "🦀".as_bytes(),
    ];
    let mut corpus = DATA
        .get_or_init(|| {
            let mut bytes = Vec::new();
            let mut frame = Vec::new();
            for i in 0..1_000_000u32 {
                frame.clear();
                let count = next() % 6;
                let declared = match i % 10 {
                    0 => u32::MAX,
                    1 => 1 << 26,
                    2 => count + 1,
                    _ => count,
                };
                frame.extend(declared.to_le_bytes());
                for n in 0..count {
                    let part = fragments[next() as usize % fragments.len()];
                    if i % 7 == 0 && n == 0 {
                        frame.extend(1u32.to_le_bytes());
                        frame.push((i >> 3) as u8);
                    } else {
                        frame.extend((part.len() as u32).to_le_bytes());
                        frame.extend(part);
                    }
                }
                if i % 8 == 0 {
                    frame.truncate(next() as usize % frame.len());
                } else if i % 8 == 1 {
                    frame.extend(next().to_le_bytes());
                }
                bytes.push(u8::try_from(frame.len()).unwrap());
                bytes.extend(&frame);
            }
            bytes
        })
        .as_slice();
    let mut total = 0;
    let mut accepted = [0usize; 5];
    while let Some((&n, rest)) = corpus.split_first() {
        let (data, tail) = rest.split_at(n as usize);
        corpus = tail;
        for op in 0..4 {
            let (lent, nonempty) = (op & 1 != 0, op & 2 != 0);
            let want = stock::decode(data, lent, nonempty);
            let got = decode(data, lent, nonempty);
            assert_eq!(got, want, "pool case {total} op {op} {data:02x?}");
            accepted[op] += usize::from(want.1.is_ok());
        }
        let want = stock::string(data);
        assert_eq!(string(data), want, "owned string case {total} {data:02x?}");
        accepted[4] += usize::from(want.1.is_ok());
        total += 1;
    }
    for (op, count) in accepted.iter().enumerate() {
        assert!(*count > 0 && *count < total);
        println!("owned_{op}: {total} vectors, {count} accepted");
    }
}
