// @ref LLP 0047.010.000#two-implementations — ask Pilot to reassemble
// every proposal, then reuse its typed branch semantics. Test only.
use super::super::{Labels, Op, flow, isa, window};
use super::Verdict;
use std::collections::BTreeMap;
use std::sync::LazyLock;

static PLAIN: LazyLock<BTreeMap<u32, &'static str>> = LazyLock::new(|| {
    include_str!("plain.tsv")
        .lines()
        .map(|s| {
            let (w, text) = s.split_once('\t').unwrap();
            (u32::from_str_radix(w, 16).unwrap(), text)
        })
        .collect()
});
static LABELS: LazyLock<Labels> =
    LazyLock::new(|| (0..256).map(|pc| (format!("p{pc}"), pc)).collect());
const BACK: u32 = 0xd1001108;
const NEXT: u32 = 0x91001108;
const INIT: u32 = 0x2941392d;
const RET: u32 = 0xd65f03c0;

pub struct Witness {
    roles: (usize, usize, bool),
    source: Vec<String>,
}

// Proposal only. In the regular compiler the author already provides
// the source listing. This adapter lets the two trials take equal input.
fn proposal(w: u32, pc: usize) -> Result<String, String> {
    let target = |shift: u32, bits: u32| {
        let rel = ((w >> shift) << (32 - bits)) as i32 >> (32 - bits);
        pc as i32 + rel
    };
    let width = if w >> 31 == 0 { 'w' } else { 'x' };
    let reg = w & 31;
    let neg = if w & 0x1000000 == 0 { "" } else { "n" };
    Ok(match w {
        BACK => "sub x8, x8, #4".into(),
        NEXT => "add x8, x8, #4".into(),
        INIT => "ldp w13, w14, [x9, #8]".into(),
        RET => "ret".into(),
        _ if w >> 26 == 5 => format!("b p{}", target(0, 26)),
        _ if w & 0xff000010 == 0x54000000 && w & 15 <= 2 => {
            let name = ["eq", "ne", "hs"][(w & 15) as usize];
            format!("b.{name} p{}", target(5, 19))
        }
        _ if w & 0x7e000000 == 0x34000000 => {
            format!("cb{neg}z {width}{reg}, p{}", target(5, 19))
        }
        _ if w & 0x7e000000 == 0x36000000 => {
            let bit = ((w >> 19) & 31) | ((w >> 31) << 5);
            format!("tb{neg}z {width}{reg}, #{bit}, p{}", target(5, 14))
        }
        _ => PLAIN
            .get(&w)
            .ok_or_else(|| format!("unknown word at {pc}"))?
            .to_string(),
    })
}

pub fn propose(words: &[u32], debit: usize, init: usize, forward: bool) -> Result<Witness, String> {
    if !(1..=256).contains(&words.len()) {
        return Err("bad length".into());
    }
    Ok(Witness {
        roles: (debit, init, forward),
        source: words
            .iter()
            .enumerate()
            .map(|(pc, &w)| proposal(w, pc))
            .collect::<Result<_, _>>()?,
    })
}

fn checked(
    words: &[u32],
    debit: usize,
    init: usize,
    forward: bool,
    witness: &Witness,
) -> Result<Vec<Op>, String> {
    if !(1..=256).contains(&words.len())
        || witness.source.len() != words.len()
        || witness.roles != (debit, init, forward)
        || debit >= words.len()
        || init >= words.len()
        || debit == init
    {
        return Err("invalid sites or stale witness".into());
    }
    let step = if forward { NEXT } else { BACK };
    let mut ops = Vec::new();
    for (pc, (&w, line)) in words.iter().zip(&witness.source).enumerate() {
        let (op, encoded) = isa::parse(line, pc, &LABELS)?;
        let allowed = match op {
            Op::Ret => w == RET,
            Op::Branch(test, _) => match test {
                isa::Test::Always => w >> 26 == 5,
                isa::Test::Bit(isa::Z, _) | isa::Test::Bit(isa::C, true) => {
                    w & 0xff000010 == 0x54000000 && w & 15 <= 2
                }
                isa::Test::Zero(0..=15, ..) => w & 0x7e000000 == 0x34000000,
                isa::Test::BitZero(0..=15, ..) => w & 0x7e000000 == 0x36000000,
                _ => false,
            },
            _ => w == INIT || w == step || PLAIN.contains_key(&w),
        };
        if w != encoded
            || !allowed
            || (pc == debit) != (w == step)
            || (pc == init) != (w == INIT)
            || flow::successors(op, pc)
                .iter()
                .any(|&(_, to)| to >= words.len())
        {
            return Err(format!("unmatched instruction, role or edge at {pc}"));
        }
        ops.push(op);
    }
    Ok(ops)
}

pub fn verify(
    words: &[u32],
    debit: usize,
    init: usize,
    forward: bool,
    witness: &Witness,
) -> Verdict {
    match checked(words, debit, init, forward, witness) {
        Err(err) => Verdict::Unsupported(err),
        Ok(ops) => window::unpaid_path(&ops, debit, init).map_or(Verdict::Accept, Verdict::Reject),
    }
}

pub fn assess(words: &[u32], debit: usize, init: usize, forward: bool) -> Verdict {
    match propose(words, debit, init, forward) {
        Ok(w) => verify(words, debit, init, forward, &w),
        Err(err) => Verdict::Unsupported(err),
    }
}

#[test]
fn reassemble_even_dead_code() {
    let mut words = vec![BACK, INIT, RET];
    words.extend(PLAIN.keys());
    words.push(RET);
    let w = propose(&words, 0, 1, false).unwrap();
    assert_eq!(verify(&words, 0, 1, false, &w), Verdict::Accept);
    words[3] = RET;
    assert!(matches!(
        verify(&words, 0, 1, false, &w),
        Verdict::Unsupported(_)
    ));
    assert_eq!(assess(&words, 0, 1, false), Verdict::Accept);
}

#[test]
fn pilot_accepts_more_branch_forms_than_the_experiment() {
    let words = [BACK, INIT, 0x54000023, RET];
    let w = Witness {
        roles: (0, 1, false),
        source: ["sub x8, x8, #4", "ldp w13, w14, [x9, #8]", "b.lo p3", "ret"]
            .map(String::from)
            .into(),
    };
    assert_eq!(isa::parse(&w.source[2], 2, &LABELS).unwrap().1, words[2]);
    assert!(matches!(
        verify(&words, 0, 1, false, &w),
        Verdict::Unsupported(_)
    ));
}

// Instrumentation only, outside the frozen comparison. Model the
// compiler with typed operations already in hand. No admission check.
pub(super) fn typed_cost(rows: &[super::Row], f: bool) {
    use std::hint::black_box;
    let graphs: Vec<_> = rows
        .iter()
        .map(|r| {
            let w = propose(&r.words, r.debit, r.init, f).unwrap();
            checked(&r.words, r.debit, r.init, f, &w).unwrap()
        })
        .collect();
    for i in 0..=8 {
        let started = std::time::Instant::now();
        for (ops, r) in graphs.iter().zip(rows) {
            black_box(window::unpaid_path(black_box(ops), r.debit, r.init));
        }
        println!("typed_us {i} {}", started.elapsed().as_micros());
    }
}
