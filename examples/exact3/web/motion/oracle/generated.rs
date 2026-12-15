// Fixed seed. Every document is compared against a fresh typed session.
// Retain the original bytes for the independent browser ABI comparison.
include!(env!("BINDINGS"));
use exact_motion::gesture::GestureError;
use exact_web_motion::{codec, Motion};
use std::io::{BufWriter, Write};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[(self.next() % choices.len() as u64) as usize]
    }
    fn num(&mut self) -> String {
        if self.next() % 3 == 0 {
            self.pick(&[
                "", "0", "-1", "1e-2", "NaN", "inf", "1e400", ".5", "1.5", "1e-", "0.001",
            ])
            .into()
        } else {
            format!("{}.{}", self.next() % 500, self.next() % 10000)
        }
    }
    fn clause(&mut self) -> String {
        let v = self.num();
        let scroll = self.pick(&[
            "",
            ", scroll=yield",
            ",scroll=block",
            ", scroll=directional",
            ",scroll=handoff",
            ", scroll=bad",
        ]);
        match self.next() % 11 {
            0 => format!(
                "swipe({},knee={v}{scroll})",
                self.pick(&["right", "left", "both", ""])
            ),
            1 => format!(
                "detents({},0,{v},720{scroll})",
                self.pick(&["translate", "height", "opacity"])
            ),
            2 => format!("height-drag(min=0,max=720,detents=0 {v} 720{scroll})"),
            3 => format!(
                "photo-transform(cx={v},cy={},max-scale=3{scroll})",
                self.num()
            ),
            4 => format!("tap(taps={},slop={v}{scroll})", self.next() % 7),
            5 => format!("long-press(duration={v}{scroll})"),
            6 => format!(
                "pan({},slop={v},pointers={}..{}{scroll})",
                self.pick(&["x", "y", "any", "z"]),
                self.next() % 3,
                self.next() % 4
            ),
            7 => format!("pinch(min-delta={v}{scroll})"),
            8 => format!("rotate(min-deg={v}{scroll})"),
            9 => self
                .pick(&[
                    "tap",
                    "rotate",
                    "pan(x)",
                    "pinch",
                    "tap()",
                    "pan(foo(bar))",
                    "",
                ])
                .into(),
            _ => format!("tap;pan;sequence(0,1,gap={v})"),
        }
    }
    fn css(&mut self) -> String {
        let prop = self.pick(&[
            "translate",
            "height",
            "opacity",
            "scale",
            "rotate",
            "all",
            "none",
            "color",
            "unset",
            "unknown",
            "",
        ]);
        let v = self.num();
        let unit = self.pick(&["ms", "s", "s", "ms", "", "px"]);
        let timing = match self.next() % 6 {
            0 => format!("-exact-spring({},12,1)", self.num()),
            1 => format!("linear(0,{} 50%,1)", self.num()),
            2 => format!(
                "steps({},{})",
                self.next() % 20,
                self.pick(&["jump-end", "start", "invalid"])
            ),
            3 => format!("cubic-bezier(0.5,{},0.3,1)", self.num()),
            _ => self
                .pick(&[
                    "ease",
                    "linear",
                    "ease-out",
                    "-exact-spring()",
                    "linear(0,steps(1),1)",
                    "",
                ])
                .into(),
        };
        format!(
            "{prop} {v}{unit} {timing} {}",
            self.pick(&["", "-1ms", "0s", "0.1s", ""])
        )
    }
    fn document(&mut self, i: usize, dsl: bool) -> Vec<u8> {
        if i < 256 {
            return vec![i as u8];
        }
        if i < 512 {
            let mut s = if dsl {
                b"tap(".to_vec()
            } else {
                b"all 1s ".to_vec()
            };
            s.push(i as u8);
            if dsl {
                s.push(b')')
            }
            return s;
        }
        let edge = if dsl {
            match i {
                512..=514 => Some(vec!["tap"; i - 257].join(";")),
                515..=517 => Some(format!(
                    "detents(height,{})",
                    (0..i - 500)
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                )),
                518 => Some("tap;pan;sequence(1,0);sequence(0,1)".into()),
                519 => Some("tap;pan;exclusive(0,1);simultaneous(1,0)".into()),
                520 => Some(format!("tap;pan{}", ";simultaneous(0,1)".repeat(257))),
                _ => None,
            }
        } else {
            match i {
                512..=514 => Some(vec!["all 1s"; i - 505].join(",")),
                515..=517 => Some(format!("all 1s linear({})", vec!["0"; i - 451].join(","))),
                _ => None,
            }
        };
        if let Some(t) = edge {
            return t.into_bytes();
        }
        let mut s = if dsl { self.clause() } else { self.css() };
        if self.next() % 3 == 0 {
            s.push_str(if dsl {
                self.pick(&[";", ";\n", ", "])
            } else {
                ", "
            });
            s.push_str(&if dsl { self.clause() } else { self.css() });
            if dsl {
                s.push_str(self.pick(&[
                    "",
                    ";exclusive(0,1)",
                    ";require-failure(1,0)",
                    ";simultaneous(0,1)",
                    ";sequence(0,2)",
                ]))
            }
        }
        let mut bytes = s.into_bytes();
        let at = (self.next() % (bytes.len() as u64 + 1)) as usize;
        match self.next() % 16 {
            0 => bytes.insert(at, self.next() as u8),
            1 => bytes.truncate(at),
            2 => bytes.insert(at, b'\n'),
            3 => bytes.insert(at, 0),
            4 => bytes.extend_from_slice(b"\xff\xc0"),
            5 => bytes.insert(at, b'('),
            6 => bytes.extend_from_slice("\u{2002}".as_bytes()),
            _ => {}
        }
        bytes
    }
}

fn diagnostic(e: GestureError) -> Vec<u64> {
    use GestureError::*;
    let (tag, s) = match e {
        InvalidSpec(s) => (0, s),
        ConflictingRelation(s) => (6, s),
        RecognizerLimitExceeded => return vec![4],
        CyclicRelation => return vec![7],
        DepthExceeded => return vec![8],
        e => panic!("unexpected error {e:?}"),
    };
    std::iter::once(tag)
        .chain(s.bytes().map(u64::from))
        .collect()
}
fn main() {
    let mut args = std::env::args().skip(1);
    let total: usize = args.next().unwrap().parse().unwrap();
    let mut out = BufWriter::new(std::fs::File::create(args.next().unwrap()).unwrap());
    let mut rng = Rng(0xa41f6aaf905f);
    let mut edges = [0.; 2048];
    let mut state = vec![0; 200000];
    let mut reply = vec![0; 200000];
    let mut a = [0u64; 17];
    let mut successes = [0usize; 3];
    let mut counts = [0usize; 4];
    for i in 0..total {
        let node = if i < 256 {
            i as f64
        } else {
            f64::from_bits(rng.next())
        };
        let got = wm_node_from_f64(node).unwrap();
        assert_eq!(
            got,
            codec::node_from_f64(node).unwrap_or(u64::MAX),
            "node {i} {node:?}"
        );
        counts[0] += 1;
        let size = i % 67;
        let mut chain = [0u64; 66];
        let mut actual = [0u64; 66];
        for v in &mut chain[..size] {
            *v = ((rng.next() >> 11) as f64).to_bits()
        }
        if size != 0 && i % 3 == 0 {
            chain[i / 3 % size] = rng.next()
        }
        let expected = codec::decode_hit_chain(
            &chain[..size]
                .iter()
                .copied()
                .map(f64::from_bits)
                .collect::<Vec<_>>(),
        );
        let ok = wm_decode_hit_chain(&chain[..size], &mut actual).unwrap();
        assert_eq!(
            ok.then_some(&actual[..size]),
            expected.as_deref(),
            "chain {i} {:?}",
            &chain[..size]
        );
        successes[0] += usize::from(ok);
        counts[1] += 1;
        for (k, op) in [1, 31].into_iter().enumerate() {
            let bytes = rng.document(i, op == 31);
            let text = String::from_utf8_lossy(&bytes);
            let mut reference = Motion::new();
            let expected = if op == 1 {
                vec![u64::from(reference.transitions(17, &text))]
            } else {
                match reference.register_gesture_dsl(17, &text) {
                    Ok(ids) => std::iter::once(1)
                        .chain(ids.into_iter().map(|id| u64::from(id.0)))
                        .collect(),
                    Err(e) => diagnostic(e),
                }
            };
            a[0] = 0;
            assert_eq!(
                wm_call(&mut state, &a, b"", &mut reply, &mut edges).unwrap(),
                1
            );
            a[0] = op;
            a[1] = 17;
            let n = wm_call(&mut state, &a, text.as_bytes(), &mut reply, &mut edges)
                .unwrap_or_else(|e| panic!("op {op} case {i} {text:?} {e:?}"));
            assert_eq!(
                &reply[..n as usize],
                expected,
                "op {op} case {i} {text:?} raw {bytes:?}"
            );
            successes[k + 1] += usize::from(expected[0] == 1);
            counts[k + 2] += 1;
            out.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes())
                .unwrap();
            out.write_all(&bytes).unwrap();
        }
    }
    out.flush().unwrap();
    println!(
        "{} {} {} {} {} {} {}",
        counts[0], counts[1], counts[2], counts[3], successes[0], successes[1], successes[2]
    );
}
