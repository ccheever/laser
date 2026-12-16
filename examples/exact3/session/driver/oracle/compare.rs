include!("private.inc");
include!("generated.rs");
#[path = "session.rs"]
mod k;
fn main() {
    let mut seed = 41u32;
    let mut valid = 0;
    let mut changes = 0;
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut other = 0x27b569e20d9a_u64;
    let mut ran = 0;
    for i in 0..count {
        generated(i, &mut other);
        ran += 1;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 8
        };
        let x = next();
        let arg = match i % 12 {
            0 => format!("+{x}"),
            1 => format!("+{}.{:04}e-{}", x, next(), next() % 400),
            2 => format!("+-{x}e{}", next() % 400),
            3 => format!("++{x}e+{}", next() % 400),
            4 => format!("+.{x}"),
            5 => format!("+{x}e"),
            6 => format!("+{x}.\n"),
            7 => format!("+{x}e-900"),
            8 => format!("+{x}.{}e{}", next(), next() % 350),
            9 => format!("+{}{}", x, char::from(next() as u8)),
            10 => format!("+{}.{x}", "0".repeat((next() % 50) as usize)),
            _ => format!("{x}"),
        };
        let mut bits = [0];
        let action =
            k::ses_run_step(21, 0, false, false, false, true, arg.as_bytes(), &mut bits).unwrap();
        let got = match action {
            8 => Some(bits[0]),
            15 => None,
            _ => panic!("{arg:?}"),
        };
        let expected = clock(&arg).ok().map(f64::to_bits);
        assert_eq!(got, expected, "{arg:?}");
        let mut decimal = k::SesDriverDecimal::default();
        let mut compact = [0; 824];
        let mut len = 0;
        let mut chunks = arg.as_bytes().chunks(i % 11 + 1).peekable();
        while let Some(s) = chunks.next() {
            len = k::ses_driver_decimal(&mut decimal, s, chunks.peek().is_none(), &mut compact)
                .unwrap();
            if len == 0 {
                break;
            }
        }
        let state = k::ses_driver_event(21, false, false, false, &compact[..len as usize]).unwrap();
        assert!(matches!(state.op, 8 | 15));
        assert_eq!(
            (state.op == 8).then_some(state.clock),
            expected,
            "paged clock {arg:?}"
        );
        valid += usize::from(got.is_some());
        let n = (next() % 21) as usize;
        let mut body = [0; 20];
        for b in &mut body[..n] {
            *b = next() as u8;
        }
        let mut dst = [0; 80];
        let count = k::ses_driver_http(b"P", b"/", &body[..n], &mut dst).unwrap();
        let want = format_requests(&[("P".to_string(), "/".to_string(), body[..n].to_vec())]);
        assert_eq!(&dst[..count as usize], want.as_bytes(), "{:?}", &body[..n]);
        let mut stream = k::SesDriverStream::default();
        let mut bytes = Vec::new();
        for (j, mut piece) in [&b"P"[..], &b"/"[..], &body[..n]].into_iter().enumerate() {
            let mut first = j > 0;
            loop {
                let take = piece.len().min(4 + i % 9);
                assert!(
                    k::ses_driver_chunk(
                        &mut stream,
                        &piece[..take],
                        take == piece.len(),
                        first,
                        &mut dst
                    )
                    .unwrap(),
                    "chunk {i} {piece:?}"
                );
                bytes.extend_from_slice(&dst[..stream.written as usize]);
                piece = &piece[stream.read as usize..];
                if piece.is_empty() {
                    break;
                }
                assert!(stream.read != 0);
                first = false;
            }
        }
        assert_eq!(
            &bytes[..stream.end as usize],
            want.as_bytes(),
            "chunked HTTP {i} {:?}",
            &body[..n]
        );
        changes += usize::from(std::str::from_utf8(&body[..n]).is_err());
    }
    println!("{} {} {}", ran, valid, changes);
}
