//! Paired socket traffic using the unmodified public caller and wire API.
//! Feed one of two executables with the same seed. Compare entire records.
use exact_engine_api::{Engine, Verdict};
use exact_session::{
    api::{self, Answer, Code, Op, Refused, Reply, Request},
    client::Client,
};
use std::io::{BufReader, BufWriter, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed >> 24
}

fn text(seed: &mut u64, index: usize) -> String {
    let parts = [
        "", "a", ".", "x\n", "⛰", "e\u{301}", "\"", "\\", "\0", "\t", "λ", "\u{7f}", "\u{80}",
    ];
    if index % 4096 == 1 {
        return "µ".repeat(4096);
    }
    let mut s = String::new();
    for _ in 0..next(seed) % 8 {
        s.push_str(parts[next(seed) as usize % parts.len()]);
    }
    s
}

fn field(out: &mut impl Write, value: &str) {
    out.write_all(&(value.len() as u64).to_le_bytes()).unwrap();
    out.write_all(value.as_bytes()).unwrap();
}

fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let mut out = BufWriter::new(std::fs::File::create(Path::new(&path)).unwrap());
    let mut seed = 0xf49435;
    let mut count = 0usize;
    for _ in 0..15625 {
        let (a, b) = UnixStream::pair().unwrap();
        let mut client = Client::over(a).unwrap();
        let mut peer = BufReader::new(b);
        for seq in 1..=64u64 {
            let actual = match next(&mut seed) % 7 {
                0 => 0,
                1 => u64::MAX,
                2 => next(&mut seed),
                _ => seq,
            };
            let checkpoint = text(&mut seed, count);
            let result = match next(&mut seed) % 4 {
                0 => Ok(Answer::Verdict(Verdict::Accepted)),
                1 => Ok(Answer::Held(text(&mut seed, count))),
                _ => Err(Refused::new(Code::Missed, text(&mut seed, count))),
            };
            api::send(
                peer.get_mut(),
                &Reply {
                    seq: actual,
                    checkpoint,
                    result,
                },
            )
            .unwrap();
            let verdict = client.run();
            let request: Request = api::receive(&mut peer).unwrap().unwrap();
            assert!(
                matches!(request.op, Op::Run) && request.seq == seq,
                "{count}"
            );
            out.write_all(&[match verdict {
                Verdict::Accepted => 1,
                Verdict::Idle => 2,
                v => panic!("unexpected {v:?} at {count}"),
            }])
            .unwrap();
            field(&mut out, &client.checkpoint());
            count += 1;
        }
        let errors = client.refusals();
        out.write_all(&(errors.len() as u64).to_le_bytes()).unwrap();
        for r in errors {
            out.write_all(&[r.code as u8]).unwrap();
            field(&mut out, &r.message);
        }
    }
    out.flush().unwrap();
    println!("{count}");
}
