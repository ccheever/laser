// @ref LLP 0047.010.000#two-implementations — check a local invariant or a failing path against inert words.
use super::Verdict;
use std::collections::VecDeque;
use std::sync::LazyLock;

const LIMIT: usize = 256;
const SUB: u32 = 0xd1001108;
const ADD: u32 = 0x91001108;
const INIT: u32 = 0x2941392d;
const RET: u32 = 0xd65f03c0;

static PLAIN: LazyLock<Vec<u32>> = LazyLock::new(|| {
    let mut words: Vec<_> = include_str!("plain.tsv")
        .lines()
        .map(|line| {
            let (hex, _) = line.split_once('\t').expect("fixed plain.tsv row");
            u32::from_str_radix(hex, 16).expect("fixed plain.tsv word")
        })
        .collect();
    words.sort_unstable();
    words
});

enum Edges {
    Exit,
    One([u8; 1]),
    Two([u8; 2]),
}

impl Edges {
    fn targets(&self) -> &[u8] {
        match self {
            Self::Exit => &[],
            Self::One(xs) => xs,
            Self::Two(xs) => xs,
        }
    }
}

// The verifier always runs this decoder itself. Witnesses carry no graph.
fn decode(words: &[u32], debit: usize, init: usize, forward: bool) -> Result<Vec<Edges>, String> {
    let n = words.len();
    if !(1..=LIMIT).contains(&n) || debit >= n || init >= n || debit == init {
        return Err("invalid image length or role sites".into());
    }
    let debit_word = if forward { ADD } else { SUB };
    let mut graph = Vec::with_capacity(n);
    for (pc, &w) in words.iter().enumerate() {
        if (pc == debit) != (w == debit_word) || (pc == init) != (w == INIT) {
            return Err(format!("role mismatch at {pc}"));
        }
        let next = || {
            if pc + 1 >= n {
                Err(format!("invalid fallthrough at {pc}"))
            } else {
                Ok((pc + 1) as u8)
            }
        };
        let branch = |lo: u32, width: u32| {
            // Sign extend the immediate in units of words, relative to this PC.
            let delta = ((w << (32 - lo - width)) as i32) >> (32 - width);
            let dest = pc as i32 + delta;
            if (0..n as i32).contains(&dest) {
                Ok(dest as u8)
            } else {
                Err(format!("invalid branch at {pc} to {dest}"))
            }
        };
        let edges = if w == RET {
            Edges::Exit
        } else if w >> 26 == 0b000101 {
            Edges::One([branch(0, 26)?])
        } else if matches!(w & 0xff00_001f, 0x5400_0000..=0x5400_0002)
            || w & 0x7e00_0010 == 0x3400_0000
        {
            // B.eq/ne/hs or CBZ/CBNZ. Bit 4 excludes registers 16..31 for CB.
            Edges::Two([next()?, branch(5, 19)?])
        } else if w & 0x7e00_0010 == 0x3600_0000 {
            // TBZ/TBNZ for either register width and any bit index.
            Edges::Two([next()?, branch(5, 14)?])
        } else if w == debit_word || w == INIT || PLAIN.binary_search(&w).is_ok() {
            Edges::One([next()?])
        } else {
            return Err(format!("unknown word {w:08x} at {pc}"));
        };
        graph.push(edges);
    }
    Ok(graph)
}

// A set of possible entry states at each PC. Zero allows unreachable code.
const EMPTY: u8 = 1;
const PAID: u8 = 2;

struct Invariant([u8; LIMIT / 4]);

impl Invariant {
    fn states(&self, pc: usize) -> u8 {
        (self.0[pc / 4] >> (2 * (pc % 4))) & 3
    }
}

enum Claim {
    Closed(Invariant),
    Path(Box<[u8]>),
}

pub struct Witness {
    // Exact binding, including unreachable words. Valid images determine the
    // unique role indices and mode, which decode rechecks on every use.
    image: Box<[u32]>,
    claim: Claim,
}

fn check_closed(edges: &[Edges], debit: usize, init: usize, set: &Invariant) -> Verdict {
    if set.states(0) & EMPTY == 0 {
        return Verdict::Unsupported("certificate omits entry".into());
    }
    if (edges.len()..LIMIT).any(|pc| set.states(pc) != 0) {
        return Verdict::Unsupported("certificate names an absent site".into());
    }
    for (pc, outgoing) in edges.iter().enumerate() {
        let states = set.states(pc);
        if states == 0 {
            continue;
        }
        let required = if pc == debit {
            PAID
        } else if pc == init {
            if states & EMPTY != 0 {
                return Verdict::Unsupported("certificate permits unpaid init".into());
            }
            EMPTY
        } else {
            states
        };
        for &to in outgoing.targets() {
            if required & !set.states(to as usize) != 0 {
                return Verdict::Unsupported(format!("certificate misses transfer {pc} -> {to}"));
            }
        }
    }
    Verdict::Accept
}

fn check_path(edges: &[Edges], debit: usize, init: usize, path: &[u8]) -> Verdict {
    // A simple path in the product graph needs at most two visits per PC.
    if path.first() != Some(&0) || path.len() > edges.len() * 2 {
        return Verdict::Unsupported("invalid path start or length".into());
    }
    let mut paid = false;
    for (i, &site) in path.iter().enumerate() {
        let pc = site as usize;
        // Entry is in range. Every subsequent PC was a checked edge target.
        if pc == init && !paid {
            if i + 1 != path.len() {
                return Verdict::Unsupported("path continues after failure".into());
            }
            return Verdict::Reject(path.iter().map(|&p| p as usize).collect());
        }
        if pc == init || pc == debit {
            paid = pc == debit;
        }
        let Some(to) = path.get(i + 1) else {
            return Verdict::Unsupported("path ends without failure".into());
        };
        if !edges[pc].targets().contains(to) {
            return Verdict::Unsupported(format!("invalid path edge {pc} -> {to}"));
        }
    }
    Verdict::Unsupported("missing failure".into())
}

pub fn verify(
    words: &[u32],
    debit: usize,
    init: usize,
    forward: bool,
    witness: &Witness,
) -> Verdict {
    let graph = match decode(words, debit, init, forward) {
        Ok(graph) => graph,
        Err(reason) => return Verdict::Unsupported(reason),
    };
    if words != witness.image.as_ref() {
        return Verdict::Unsupported("stale image".into());
    }
    match &witness.claim {
        Claim::Closed(set) => check_closed(&graph, debit, init, set),
        Claim::Path(path) => check_path(&graph, debit, init, path),
    }
}

// Untrusted search. State IDs are 2 * pc + permission. The predecessor map
// yields a shortest violation, or its domain gives an inductive invariant.
pub fn propose(words: &[u32], debit: usize, init: usize, forward: bool) -> Result<Witness, String> {
    let graph = decode(words, debit, init, forward)?;
    let mut parent = [usize::MAX; LIMIT * 2];
    parent[0] = 0;
    let mut queue = VecDeque::from([0usize]);
    let mut set = Invariant([0; LIMIT / 4]);
    while let Some(id) = queue.pop_front() {
        let pc = id / 2;
        let paid = id % 2 == 1;
        if pc == init && !paid {
            let mut path = vec![pc as u8];
            let mut cursor = id;
            while cursor != 0 {
                cursor = parent[cursor];
                path.push((cursor / 2) as u8);
            }
            path.reverse();
            return Ok(Witness {
                image: words.into(),
                claim: Claim::Path(path.into()),
            });
        }
        set.0[id / 8] |= 1 << (id % 8);
        let after = pc == debit || (paid && pc != init);
        for &to in graph[pc].targets() {
            let child = 2 * to as usize + usize::from(after);
            if parent[child] == usize::MAX {
                parent[child] = id;
                queue.push_back(child);
            }
        }
    }
    Ok(Witness {
        image: words.into(),
        claim: Claim::Closed(set),
    })
}

pub fn assess(words: &[u32], debit: usize, init: usize, forward: bool) -> Verdict {
    match propose(words, debit, init, forward) {
        Ok(witness) => verify(words, debit, init, forward, &witness),
        Err(reason) => Verdict::Unsupported(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{Accept, Reject, Unsupported};

    const PLAIN_STEP: u32 = 0x910004ce;
    const BACK: u32 = 0x17ffffff; // B -1

    fn unsupported(verdict: Verdict) {
        assert!(matches!(verdict, Unsupported(_)), "{verdict:?}");
    }

    #[test]
    fn mode_and_unique_roles() {
        assert_eq!(assess(&[SUB, INIT, RET], 0, 1, false), Accept);
        assert_eq!(assess(&[ADD, INIT, RET], 0, 1, true), Accept);
        assert_eq!(assess(&[INIT, SUB, RET], 1, 0, false), Reject(vec![0]));
        unsupported(assess(&[SUB, INIT, RET], 0, 1, true));
        unsupported(assess(&[ADD, INIT, RET], 0, 1, false));
        for extra in [ADD, SUB, INIT] {
            unsupported(assess(&[SUB, INIT, RET, extra, RET], 0, 1, false));
        }
        unsupported(assess(&[SUB, INIT, RET], 1, 0, false));
        unsupported(assess(&[SUB, INIT, RET], 0, 0, false));
        unsupported(assess(&[SUB, RET, RET], 0, 1, false));
        unsupported(assess(&[RET, INIT, RET], 0, 1, false));
        unsupported(assess(&[SUB, INIT, RET], usize::MAX, 1, false));
        unsupported(assess(&[], 0, 1, false));
    }

    #[test]
    fn both_outcomes_and_signed_displacements() {
        // Every taken edge skips the debit. Reversing the layout makes the
        // fallthrough fail instead. A conditional backedge repeats the init.
        for base in [
            0x54000000u32,
            0x54000001,
            0x54000002,
            0x3400000f,
            0x35000000,
            0xb4000000,
            0xb500000f,
            0x36000000,
            0x37f8000f,
            0xb6000000,
            0xb7f8000f,
        ] {
            let plus_two = base | (2 << 5);
            assert_eq!(
                assess(&[plus_two, SUB, INIT, RET], 1, 2, false),
                Reject(vec![0, 2])
            );
            assert_eq!(
                assess(&[plus_two, INIT, SUB, RET], 2, 1, false),
                Reject(vec![0, 1])
            );
            let minus_one = base
                | if base & 0x7e000000 == 0x36000000 {
                    0x0007ffe0
                } else {
                    0x00ffffe0
                };
            assert_eq!(
                assess(&[SUB, INIT, minus_one, RET], 0, 1, false),
                Reject(vec![0, 1, 2, 1])
            );
        }
    }

    #[test]
    fn whole_image_and_bad_targets() {
        for bad in [
            0xd503201f, 0xd65f0000, 0x94000000, 0x54000003, 0x54000010, 0x34000010, 0xb500001f,
            0x36000010, 0xb700001f, 0x14000002, 0x17fffffc, 0x54000040, 0x34ffff80, 0x36000040,
            0x37ffff80, 0x16000000, 0x54800000, 0x36040000,
        ] {
            // PC 0 fails immediately. Unsupported anywhere takes precedence.
            unsupported(assess(&[INIT, SUB, RET, bad, RET], 1, 0, false));
        }
        for last in [PLAIN_STEP, 0x54000000, 0xb4000000, 0x37000000] {
            unsupported(assess(&[SUB, INIT, RET, last], 0, 1, false));
        }
        unsupported(assess(&[SUB, INIT], 0, 1, false));
    }

    #[test]
    fn loops_and_early_exit() {
        assert_eq!(assess(&[RET, INIT, SUB, RET], 2, 1, false), Accept);
        assert_eq!(assess(&[0x14000000, INIT, SUB, RET], 2, 1, false), Accept);
        assert_eq!(assess(&[SUB, INIT, 0x17fffffe], 0, 1, false), Accept);
        assert_eq!(
            assess(&[SUB, INIT, BACK], 0, 1, false),
            Reject(vec![0, 1, 2, 1])
        );
        // Both paid and unpaid visits to PC 0. Repeated debits do not accumulate.
        assert_eq!(
            assess(&[0x54000040, RET, SUB, 0x17fffffd, INIT, RET], 2, 4, false),
            Accept
        );
        assert_eq!(
            assess(&[SUB, 0x54ffffe0, INIT, BACK], 0, 2, false),
            Reject(vec![0, 1, 2, 3, 2])
        );
    }

    #[test]
    fn maximum_image() {
        let mut image = vec![PLAIN_STEP; LIMIT];
        image[0] = SUB;
        image[254] = INIT;
        image[255] = RET;
        assert_eq!(assess(&image, 0, 254, false), Accept);
        image[255] = BACK;
        let mut path: Vec<usize> = (0..LIMIT).collect();
        path.push(254);
        assert_eq!(assess(&image, 0, 254, false), Reject(path));
        image.push(RET);
        unsupported(assess(&image, 0, 254, false));
    }

    #[test]
    fn forged_invariants() {
        let words = [SUB, INIT, RET];
        let mut w = propose(&words, 0, 1, false).unwrap();
        for byte in [0, 1, 0b01_01_01, 0b11_11_11, 0b01_01_10_01] {
            let mut set = Invariant([0; LIMIT / 4]);
            set.0[0] = byte;
            w.claim = Claim::Closed(set);
            unsupported(verify(&words, 0, 1, false, &w));
        }
        // Copy a genuine invariant onto a changed image with a new backedge.
        let mut w = propose(&words, 0, 1, false).unwrap();
        let changed = [SUB, INIT, BACK];
        w.image = changed.into();
        unsupported(verify(&changed, 0, 1, false, &w));
        let malformed = [SUB, INIT, 0x14000001];
        w.image = malformed.into();
        unsupported(verify(&malformed, 0, 1, false, &w));
    }

    #[test]
    fn all_invariants_on_four_sites() {
        let bypass = [0x54000040, SUB, INIT, RET];
        let direct = [SUB, INIT, RET, RET];
        for byte in 0..=255u8 {
            let mut set = Invariant([0; LIMIT / 4]);
            set.0[0] = byte;
            let mut w = Witness {
                image: bypass.into(),
                claim: Claim::Closed(set),
            };
            unsupported(verify(&bypass, 1, 2, false, &w));
            w.image = direct.into();
            // Require unpaid entry, paid init exclusively and unpaid return.
            // Permit surplus states elsewhere, including the unreachable RET.
            let valid = byte & 0b01_11_01 == 0b01_10_01;
            let verdict = verify(&direct, 0, 1, false, &w);
            if valid {
                assert_eq!(verdict, Accept);
            } else {
                unsupported(verdict);
            }
        }
    }

    #[test]
    fn forged_paths() {
        let words = [SUB, INIT, BACK];
        let mut w = propose(&words, 0, 1, false).unwrap();
        for path in [
            &[][..],
            &[1],
            &[0, 1],
            &[0, 1, 2],
            &[0, 1, 1],
            &[0, 255],
            &[0, 1, 2, 1, 2],
            &[0; 7],
        ] {
            w.claim = Claim::Path(path.into());
            unsupported(verify(&words, 0, 1, false, &w));
        }
        let exit = [RET, INIT, SUB, RET];
        w.image = exit.into();
        w.claim = Claim::Path(vec![0, 1].into());
        unsupported(verify(&exit, 2, 1, false, &w));
    }

    #[test]
    fn stale_claims_even_if_verdict_unchanged() {
        for start in [RET, 0x14000002] {
            let mut words = [start, SUB, INIT, RET, PLAIN_STEP, RET];
            let w = propose(&words, 1, 2, false).unwrap();
            unsupported(verify(&words, 1, 2, true, &w));
            unsupported(verify(&words, 2, 1, false, &w));
            words[4] = RET;
            unsupported(verify(&words, 1, 2, false, &w));
            assert_eq!(
                assess(&words, 1, 2, false),
                if start == RET {
                    Accept
                } else {
                    Reject(vec![0, 2])
                }
            );
        }
    }
}
