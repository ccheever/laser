// Generated codec inputs (rule R11): for each entry point (decode,
// Frame::decode_live, decode_replies) at least FUZZ_PER_MODE inputs made by
// composing grammar-level edits of valid frames, compared with K. Accepted
// inputs must re-encode to the same bytes on both sides; refused inputs
// must give the same text. A K storage refusal where Rust answers is a
// mismatch. Seeded; the first difference is printed and the run fails.
use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545f4914f6cdd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn seal(b: &mut Vec<u8>) {
    let h = b.iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ *x as u64).wrapping_mul(0x100000001b3)
    });
    b.extend(h.to_le_bytes());
}

const EDGES: [u64; 10] = [
    0,
    1,
    2,
    1 << 31,
    (1 << 32) - 2,
    (1 << 32) - 1,
    1 << 32,
    (1 << 32) + 1,
    1 << 63,
    u64::MAX,
];

fn mutate(r: &mut Rng, seeds: &[Vec<u8>], b: &[u8]) -> Vec<u8> {
    // Work on the body; the 8-byte checksum is resealed most of the time.
    let mut v = b[..b.len().saturating_sub(8)].to_vec();
    for _ in 0..1 + r.below(3) {
        let at = r.below(v.len() + 1);
        match r.below(9) {
            0 if !v.is_empty() => {
                let i = r.below(v.len());
                v[i] = r.next() as u8;
            }
            1 | 2 => {
                // A 32- or 64-bit edge value, aligned or not.
                let wide = r.below(2) == 1;
                let x = EDGES[r.below(EDGES.len())];
                let bytes = x.to_le_bytes();
                let n = if wide { 8 } else { 4 };
                let at = if r.below(2) == 0 { at & !3 } else { at };
                for k in 0..n {
                    if at + k < v.len() {
                        v[at + k] = bytes[k];
                    }
                }
            }
            3 => v.truncate(at),
            4 => {
                let n = 1 + r.below(8);
                for _ in 0..n {
                    v.insert(at.min(v.len()), r.next() as u8);
                }
            }
            5 if !v.is_empty() => {
                let n = 1 + r.below(8);
                let end = (at + n).min(v.len());
                v.drain(at.min(end)..end);
            }
            6 => {
                // Splice a run of another seed's body.
                let o = &seeds[r.below(seeds.len())];
                let o = &o[..o.len().saturating_sub(8)];
                if !o.is_empty() {
                    let s = r.below(o.len());
                    let n = 1 + r.below((o.len() - s).min(64));
                    v.truncate(at);
                    v.extend_from_slice(&o[s..s + n]);
                }
            }
            7 => v.push(r.next() as u8),
            _ => {
                // An enum tag or small count: a byte set to a small value.
                if !v.is_empty() {
                    let i = r.below(v.len());
                    v[i] = r.below(48) as u8;
                }
            }
        }
    }
    if r.below(100) < 85 {
        seal(&mut v);
    } else {
        let tail = r.below(9);
        v.extend((0..tail).map(|_| r.next() as u8));
    }
    v
}

fn main() {
    let per_mode: usize = std::env::var("FUZZ_PER_MODE")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1_000_000);
    let mut w = vec![0u32; 1 << 22];
    let mut kdst = vec![0u8; 1 << 22];
    let mut temp = vec![0u32; 300000];
    let mut buf = vec![0u8; 300000];
    let mut example = |i: u32, mode: u32, web: bool| -> Vec<u8> {
        assert_eq!(ffi::gd_example(&mut temp, i, mode, web).unwrap(), 0);
        assert_eq!(ffi::gd_encode(&mut temp, &mut buf, mode, web).unwrap(), 0);
        buf[..temp[2] as usize].to_vec()
    };
    let mut r = Rng(0x9e3779b97f4a7c15);
    // Seeds for each entry point.
    let mut frames = vec![];
    for (web, n) in [(false, 851u32), (true, 827)] {
        for i in 0..n {
            frames.push(example(i, 0, web));
        }
    }
    let mut replies = vec![];
    for (web, n) in [(false, 86u32), (true, 82)] {
        for i in 0..n {
            replies.push(example(i, 2, web));
        }
    }
    let commands: Vec<Command> = frames
        .iter()
        .flat_map(|b| decode(b).unwrap().commands)
        .collect();
    for _ in 0..2000 {
        let n = 2 + r.below(19);
        let f = Frame {
            commands: (0..n)
                .map(|_| commands[r.below(commands.len())].clone())
                .collect(),
            bytes: (0..r.below(64)).map(|_| r.next() as u8).collect(),
        };
        frames.push(encode(&f));
    }
    let singles: Vec<Reply> = replies
        .iter()
        .flat_map(|b| decode_replies(b).unwrap())
        .collect();
    for _ in 0..500 {
        let n = r.below(7);
        let batch: Vec<Reply> = (0..n)
            .map(|_| singles[r.below(singles.len())].clone())
            .collect();
        replies.push(encode_replies(&batch));
    }
    let mut live = vec![];
    for b in &frames {
        let mut v = vec![];
        decode(b).unwrap().encode_live(&mut v);
        live.push(v);
    }
    let mut accepted = [0usize; 3];
    let mut texts = std::collections::BTreeSet::new();
    for mode in 0..3u32 {
        let seeds = match mode {
            0 => &frames,
            1 => &live,
            _ => &replies,
        };
        for case in 0..per_mode {
            let b = if case < seeds.len() {
                seeds[case].clone()
            } else {
                let pick = r.below(seeds.len());
                mutate(&mut r, seeds, &seeds[pick])
            };
            let rust: Result<Vec<u8>, String> = match mode {
                0 => decode(&b).map(|f| encode(&f)).map_err(|e| e.0.to_string()),
                1 => Frame::decode_live(&b)
                    .map(|f| {
                        let mut v = vec![];
                        f.encode_live(&mut v);
                        v
                    })
                    .map_err(|e| e.0.to_string()),
                _ => decode_replies(&b)
                    .map(|x| encode_replies(&x))
                    .map_err(|e| e.0.to_string()),
            };
            w[0] = 0;
            let code = ffi::gd_decode(&mut w, &b, mode, false).unwrap();
            let k: Result<Vec<u8>, String> = if code == 0 {
                let e = ffi::gd_encode(&mut w, &mut kdst, mode, false).unwrap();
                if e == 0 {
                    Ok(kdst[..w[2] as usize].to_vec())
                } else {
                    Err(format!("K encode status {e}"))
                }
            } else {
                let n = ffi::gd_error(&mut kdst, code, mode).unwrap();
                Err(String::from_utf8_lossy(&kdst[..n as usize]).into_owned())
            };
            if rust != k {
                let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
                eprintln!("mode {mode} case {case}: Rust {rust:?}\nK {k:?}\ninput {hex}");
                std::process::exit(1);
            }
            match rust {
                Ok(_) => accepted[mode as usize] += 1,
                Err(t) => {
                    texts.insert((mode, t));
                }
            }
        }
        println!(
            "mode {mode}: {per_mode} generated inputs, {} accepted, 0 mismatches",
            accepted[mode as usize]
        );
    }
    println!("{} distinct refusal texts", texts.len());
}
