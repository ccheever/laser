//! @ref LLP 0047.010.000#decision-before-testing — static images only.
//! Neither checker can be called from a shipped executable.
#[path = "control.rs"]
mod control;
#[path = "independent.rs"]
mod independent;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Accept,
    Reject(Vec<usize>),
    Unsupported(String),
}

use Verdict::*;

const D: u32 = 0xd1001108;
const I: u32 = 0x2941392d;
const R: u32 = 0xd65f03c0;
const P: u32 = 0x4f00e400;

#[test]
fn unsupported_is_not_a_path() {
    for run in [control::assess, independent::assess] {
        for words in [
            &[][..],
            &[D, I],
            &[D, I, R, D, R],
            &[D, I, R, I, R],
            &[D, P, R],
            &[P, I, R],
            &[D, I, R, P],
            &[D, I, R, 0x14000001],
            &[D, I, R, 0x17fffffc],
            &[D, I, R, 0xd503201f, R],
            &[D, I, R, 0x54000003, R],
            &[D, I, R, 0x54000010, R],
            &[D, I, R, 0x34000010, R],
            &[D, I, R, 0x3600001f, R],
            &[D, I, R, 0x91001108, R],
        ] {
            assert!(
                matches!(run(words, 0, 1, false), Unsupported(_)),
                "{words:x?}"
            );
        }
        let mut long = [R; 257];
        long[..2].copy_from_slice(&[D, I]);
        assert_eq!(run(&long[..256], 0, 1, false), Accept);
        assert!(matches!(run(&long, 0, 1, false), Unsupported(_)));
        for (d, i, f) in [
            (1, 0, false),
            (0, 0, false),
            (0, 1, true),
            (0, usize::MAX, false),
        ] {
            assert!(matches!(run(&[D, I, R], d, i, f), Unsupported(_)));
        }
    }
}

#[test]
fn payment_does_not_accumulate() {
    for run in [control::assess, independent::assess] {
        // Repeat the debit. A conditional may go back to the load.
        assert!(matches!(
            run(&[D, 0x54ffffe0, I, 0x54ffffe0, R], 0, 2, false),
            Reject(_)
        ));
        // Two conditional exits, including one with outstanding payment.
        assert_eq!(run(&[D, 0x54ffffe0, 0x54000040, I, R], 0, 3, false), Accept);
        assert_eq!(run(&[I, D, R], 1, 0, false), Reject(vec![0]));
        assert_eq!(run(&[R, D, I, 0x17ffffff], 1, 2, false), Accept);
        assert_eq!(
            run(&[D, I, 0x17ffffff], 0, 1, false),
            Reject(vec![0, 1, 2, 1])
        );
    }
}

struct Row {
    debit: usize,
    init: usize,
    words: Vec<u32>,
}

fn load() -> Vec<Row> {
    std::fs::read_to_string(std::env::var("LASER_WINDOW_CASES").unwrap())
        .unwrap()
        .lines()
        .map(|s| {
            let mut fields = s.split_whitespace();
            Row {
                debit: fields.next().unwrap().parse().unwrap(),
                init: fields.next().unwrap().parse().unwrap(),
                words: fields
                    .map(|w| u32::from_str_radix(w, 16).unwrap())
                    .collect(),
            }
        })
        .collect()
}

#[test]
#[ignore = "see examples/direct/windows/run.py"]
fn window_corpus() {
    use std::io::Write;
    let rows = load();
    let key = std::fs::read_to_string(std::env::var("LASER_WINDOW_ANSWERS").unwrap()).unwrap();
    assert!(!rows.is_empty());
    assert_eq!(key.lines().count(), rows.len());
    let f = std::env::var_os("LASER_FORWARD").is_some();
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var("LASER_WINDOW_PATHS").unwrap()).unwrap(),
    );
    macro_rules! check {
        ($m:ident) => {{
            let mut base: Option<(String, $m::Witness)> = None;
            let mut stale = 0;
            for (row, label) in rows.iter().zip(key.lines()) {
                let Row {
                    words,
                    debit: d,
                    init: i,
                } = row;
                let result = $m::assess(words, *d, *i, f);
                let (id, expected) = label.split_once(' ').unwrap();
                let accept = match expected {
                    "accept" => true,
                    "reject" => false,
                    _ => panic!("unknown verdict"),
                };
                match &result {
                    Accept if accept => (),
                    Reject(path) if !accept => {
                        write!(out, "{} {id}", stringify!($m)).unwrap();
                        for pc in path {
                            write!(out, " {pc}").unwrap();
                        }
                        writeln!(out).unwrap();
                    }
                    _ => panic!(
                        "{} {id}: expected accept={accept}, got {result:?}",
                        stringify!($m)
                    ),
                }
                if let Some((name, w)) = &base
                    && id
                        .strip_prefix(name.as_str())
                        .is_some_and(|s| s.starts_with('_'))
                {
                    assert!(
                        matches!($m::verify(words, *d, *i, f, w), Unsupported(_)),
                        "stale {id}"
                    );
                    stale += 1;
                } else {
                    let w = $m::propose(words, *d, *i, f).unwrap();
                    assert!(matches!($m::verify(words, *i, *d, f, &w), Unsupported(_)));
                    assert!(matches!($m::verify(words, *d, *i, !f, &w), Unsupported(_)));
                    base = Some((id.to_string(), w));
                }
            }
            println!(
                "{} passed {} checked {stale} stale",
                stringify!($m),
                rows.len()
            );
        }};
    }
    check!(control);
    check!(independent);
    out.flush().unwrap();
}

// Compare warm wall time for the whole packet. Include proposal and
// destruction in the first measurement. Reuse already built evidence
// only in the second. No pass threshold or performance assertion.
#[test]
#[ignore = "see examples/direct/windows/run.py"]
fn window_cost() {
    use std::hint::black_box;
    use std::time::Instant;
    let rows = load();
    let f = std::env::var_os("LASER_FORWARD").is_some();
    macro_rules! measure {
        ($m:ident, $iter:expr) => {{
            let started = Instant::now();
            for r in &rows {
                let verdict = $m::assess(black_box(&r.words), r.debit, r.init, f);
                black_box(verdict);
            }
            let both = started.elapsed().as_micros();
            let witnesses: Vec<_> = rows
                .iter()
                .map(|r| $m::propose(&r.words, r.debit, r.init, f).unwrap())
                .collect();
            let started = Instant::now();
            for (r, w) in rows.iter().zip(&witnesses) {
                let verdict = $m::verify(black_box(&r.words), r.debit, r.init, f, black_box(w));
                black_box(verdict);
            }
            let verify = started.elapsed().as_micros();
            println!("us {} {} {both} {verify}", $iter, stringify!($m));
        }};
    }
    for i in 0..=8 {
        if i % 2 == 0 {
            measure!(control, i);
            measure!(independent, i);
        } else {
            measure!(independent, i);
            measure!(control, i);
        }
    }
    control::typed_cost(&rows, f);
}

// @ref LLP 0047.010.000#coverage — the real accepted solver has four
// ordinary instructions outside the trial vocabulary. Preserve this gap.
#[test]
fn early_schedule_needs_more_words() {
    use super::{Labels, isa, window};
    let (_, body) = include_str!("../../ibex3/bytecode/adjacent.lsrm")
        .split_once("  start:\n")
        .unwrap();
    let mut labels = Labels::from([("start".into(), 0)]);
    let mut lines = Vec::new();
    for line in body.lines().map(str::trim) {
        if let Some(label) = line.strip_suffix(':') {
            labels.insert(label.into(), lines.len());
        } else {
            lines.push(line);
        }
    }
    let (ops, words): (Vec<_>, Vec<_>) = lines
        .iter()
        .enumerate()
        .map(|(pc, line)| isa::parse(line, pc, &labels).unwrap())
        .unzip();
    assert_eq!((words.len(), words[45], words[47]), (141, D, I));
    assert_eq!(window::unpaid_path(&ops, 45, 47), None);
    for run in [control::assess, independent::assess] {
        assert!(matches!(run(&words, 45, 47, false), Unsupported(_)));
        for pc in [53, 54, 127, 131] {
            assert!(matches!(
                run(&[D, I, words[pc], R], 0, 1, false),
                Unsupported(_)
            ));
        }
    }
}
