// Private probe appended to a scratch copy of src/scene_delta.rs as a child
// module, so it can drive the private radix directory `Tree` and read its
// pools. Seeded scripts set and clear rows in up to four directories that
// share one pool of pages, clone them, drop them, refuse the pool's next
// page and give back an emptied pool. After every step it records the
// step's result, its counts, the pools' counts and a hash of every
// directory's rows, ranks, selection and lookups in K's terms
// (scene/radix.lsrk).
use super::*;
use alloc::vec::Vec;
extern crate std;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn mix(h: &mut (u64, u64), v: u64) {
    for half in [v & 0xffff_ffff, v >> 32] {
        h.0 = (h.0 * 1_000_003 + half) % 2_147_483_647;
        h.1 = (h.1 * 999_983 + half) % 2_147_483_629;
    }
}

const TREES: usize = 4;
// The K replay's page table holds this many pages; a script ends before it.
const PAGE_CAP: u32 = 200;

fn code(r: Result<(), CoreFault>) -> u64 {
    match r {
        Ok(()) => 0,
        Err(CoreFault::OutOfBounds) => 10,
        Err(CoreFault::AllocationRefused) => 11,
        Err(_) => 99,
    }
}

fn hash(trees: &[Option<Tree<u32>>], step: u64) -> (u64, u64) {
    let mut h = (0, 0);
    for (k, tree) in trees.iter().enumerate() {
        let Some(t) = tree else {
            mix(&mut h, 0);
            continue;
        };
        mix(&mut h, k as u64 + 1);
        mix(&mut h, u64::from(t.len()));
        let len = t.len();
        let last = len.saturating_sub(1);
        let picks = [0, len / 2, last, len, (step as u32 * 7 + k as u32) % (len + 1), (step as u32 * 13 + 3 * k as u32) % (len + 1)];
        for i in picks {
            let v = t.select(i).unwrap_or(0);
            mix(&mut h, u64::from(v));
            mix(&mut h, u64::from(t.rank(v >> 16)));
        }
        for j in 0..4u64 {
            let s = (((step * 4 + j) * 2_654_435_761) + k as u64) % 65_536;
            let s = s as u32;
            mix(&mut h, u64::from(t.get(s).unwrap_or(0)));
            mix(&mut h, u64::from(t.rank(s)));
            mix(&mut h, u64::from(t.root.as_ref().is_some_and(|l| Tree::holds(l, ROOT_SHIFT, s))));
        }
    }
    h
}

fn slot(rng: &mut Rng) -> u32 {
    match rng.below(20) {
        0..=9 => rng.below(48) as u32,
        10..=14 => [0u32, 3 * 4096, 15 * 4096][rng.below(3) as usize] + rng.below(300) as u32,
        15..=18 => rng.below(65_536) as u32,
        _ => [65_536u32, 65_537, u32::MAX][rng.below(3) as usize],
    }
}

// One step: kind (1 set, 2 clone into `a`, 3 an empty directory like it
// into `a`, 4 drop, 5 refuse the pool's next page, 6 give back), the
// directory, `a`, and for a set the slot and value (None clears).
type Step = (u64, usize, usize, u32, Option<u32>);

fn choose(rng: &mut Rng, trees: &[Option<Tree<u32>>], serial: &mut u32) -> Step {
    let live: Vec<usize> = (0..TREES).filter(|&k| trees[k].is_some()).collect();
    let t = live[rng.below(live.len() as u64) as usize];
    let a = rng.below(TREES as u64) as usize;
    match rng.below(100) {
        0..=69 => {
            let tree = trees[t].as_ref().unwrap();
            let mut s = slot(rng);
            if rng.below(10) < 3 {
                if tree.len() > 0 && rng.below(10) < 6 {
                    s = tree.select(rng.below(u64::from(tree.len())) as u32).unwrap() >> 16;
                }
                return (1, t, 0, s, None);
            }
            *serial = *serial % 65_535 + 1;
            (1, t, 0, s, Some((s & 0xffff) << 16 | *serial))
        }
        70..=77 => (2, t, a, 0, None),
        78..=81 => (3, t, a, 0, None),
        82..=89 if live.len() > 1 => (4, t, 0, 0, None),
        82..=94 => (5, t, 0, 0, None),
        _ => (6, t, 0, 0, None),
    }
}

// A bulk script first fills one directory and a clone across the whole
// slot range past the pages an emptied pool keeps, then empties both and
// gives the pool back, then runs as any other.
fn bulk(rng: &mut Rng, trees: &[Option<Tree<u32>>], serial: &mut u32, phase: &mut u32, pages: u32, keep: u32) -> Option<Step> {
    if *phase == 0 && pages > keep + 8 {
        *phase = 1;
    }
    match *phase {
        0 => {
            if rng.below(10) == 0 {
                return Some((2, 0, 1, 0, None));
            }
            let s = rng.below(65_536) as u32;
            *serial = *serial % 65_535 + 1;
            Some((1, 0, 0, s, Some(s << 16 | *serial)))
        }
        1 => {
            if let Some(k) = (1..TREES).find(|&k| trees[k].is_some()) {
                return Some((4, k, 0, 0, None));
            }
            let tree = trees[0].as_ref().unwrap();
            if tree.len() > 0 {
                return Some((1, 0, 0, tree.select(0).unwrap() >> 16, None));
            }
            *phase = 2;
            Some((6, 0, 0, 0, None))
        }
        _ => None,
    }
}

fn script(seed: u64, bulky: bool, w: &mut Vec<u64>) {
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut trees: [Option<Tree<u32>>; TREES] = Default::default();
    trees[0] = Some(Tree::default());
    let pool = trees[0].as_ref().unwrap().pool.clone();
    let values = trees[0].as_ref().unwrap().values.clone();
    let keep = crate::shared::retained_entries::<Page<u32>>() as u64;
    let mut serial = 0u32;
    let mut phase = if bulky { 0 } else { 2 };
    let steps = if bulky { 600 } else { 60 + rng.below(140) };
    for step in 0..steps {
        if pool.allocated_slots() > PAGE_CAP - 8 {
            break;
        }
        let pages = pool.allocated_slots();
        let (kind, t, a, s, value) = match bulk(&mut rng, &trees, &mut serial, &mut phase, pages, keep as u32) {
            Some(step) => step,
            None => choose(&mut rng, &trees, &mut serial),
        };
        let mut counts = CoreCounters::default();
        let mut rec = [0u64; 16];
        rec[0] = kind;
        rec[1] = t as u64;
        match kind {
            1 => {
                rec[2] = u64::from(s);
                rec[3] = u64::from(value.unwrap_or(0));
                rec[4] = code(trees[t].as_mut().unwrap().set(s, value, &mut counts));
            }
            2 => {
                rec[2] = a as u64;
                trees[a] = Some(trees[t].as_ref().unwrap().clone());
            }
            3 => {
                rec[2] = a as u64;
                trees[a] = Some(trees[t].as_ref().unwrap().empty_like());
            }
            4 => trees[t] = None,
            5 => pool.refuse_page(),
            _ => {
                rec[2] = keep;
                pool.give_back();
            }
        }
        rec[5] = counts.directory_visits;
        rec[6] = counts.pages_prepared;
        rec[7] = u64::from(pool.allocated_slots());
        rec[8] = u64::from(pool.live());
        rec[9] = pool.reclaims();
        rec[10] = u64::from(values.live());
        rec[11] = values.reclaims();
        let h = hash(&trees, step);
        rec[12] = h.0;
        rec[13] = h.1;
        rec[14] = trees.iter().filter(|t| t.is_some()).count() as u64;
        w.extend(rec);
    }
}

pub(crate) fn collect() {
    for (file, range, bulky) in [
        ("trees", 0..20u64, false),
        ("trees_b", 20..40, false),
        ("trees_c", 40..60, false),
        ("trees_d", 60..63, true),
        ("trees_e", 63..66, true),
    ] {
        let mut w = Vec::new();
        w.push(range.end - range.start);
        for seed in range {
            script(seed + 1, bulky, &mut w);
            let mut end = [0u64; 16];
            end[0] = 99;
            w.extend(end);
        }
        let bytes: Vec<u8> = w.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(std::format!("{file}.bin"), bytes).unwrap();
    }
}
