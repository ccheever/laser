//! @ref LLP 0046.037#revision — included from the disposable engine build.
use super::{ExceptionHandler, Inst, op_normal_succs, op_use_def};
use std::collections::BTreeMap;

pub type Row = [u64; 4];
pub type State = [Vec<Row>; 2];

pub struct Graph {
    pub rows: Vec<[u32; 4]>,
    pub edges: Vec<[u32; 2]>,
    pub defs: Vec<Row>,
    pub uses: Vec<Row>,
}

pub fn words(n: usize, width: u32) -> Option<u32> {
    u32::try_from(n).ok()?.checked_mul(width)
}

pub fn prepare(
    insts: &[Inst],
    handlers: &[ExceptionHandler],
    regs: u16,
) -> Option<(Graph, BTreeMap<usize, usize>)> {
    let n = insts.len();
    words(n, 4)?;
    let offset = |index: Option<usize>| match index {
        Some(t) if t < n => words(t, 4),
        Some(_) => None,
        None => Some(u32::MAX),
    };
    let mut map = BTreeMap::new();
    for (i, inst) in insts.iter().enumerate() {
        map.insert(inst.pc, i);
    }
    let mut g = Graph {
        rows: Vec::with_capacity(n),
        edges: vec![],
        defs: Vec::with_capacity(n),
        uses: Vec::with_capacity(n),
    };
    for (i, inst) in insts.iter().enumerate() {
        let (u, d) = op_use_def(inst.op, regs);
        g.uses.push(u.words());
        g.defs.push(d.words());
        let [a, b] = op_normal_succs(inst.op, i, n, &map);
        let start = words(g.edges.len(), 2)?;
        for h in handlers {
            if (h.try_start as usize) <= inst.pc
                && inst.pc < (h.try_end as usize)
                && let Some(&target) = map.get(&(h.handler_pc as usize))
            {
                words(g.edges.len().checked_add(1)?, 2)?;
                g.edges.push([offset(Some(target))?, u32::from(h.exc_reg)]);
            }
        }
        g.rows
            .push([offset(a)?, offset(b)?, start, words(g.edges.len(), 2)?]);
    }
    Some((g, map))
}

impl Graph {
    pub fn empty(&self) -> State {
        std::array::from_fn(|_| vec![[0; 4]; self.rows.len()])
    }
    pub fn budget(&self) -> u64 {
        self.rows.len() as u64 * 512 + 1
    }
    pub fn valid(&self) -> bool {
        let n = self.rows.len() * 4;
        let ok = |t: u32| t & 3 == 0 && (t as usize) < n;
        let mut end = 0;
        for &[a, b, start, next] in &self.rows {
            if (a != u32::MAX && !ok(a))
                || (b != u32::MAX && !ok(b))
                || start != end
                || next < end
                || next & 1 != 0
            {
                return false;
            }
            end = next;
        }
        end as usize == self.edges.len() * 2
            && self.edges.iter().all(|[h, _]| ok(*h))
            && self.defs.len() == self.rows.len()
            && self.uses.len() == self.rows.len()
    }
}

// The trusted-input variant receives only graphs built here. Array
// indexing remains checked in all variants, even after validation.
pub fn solve<const CARRY: bool, const CHECK: bool>(
    g: &Graph,
    state: &mut State,
    limit: u64,
) -> u64 {
    if CHECK && (limit == u64::MAX || !g.valid() || state.iter().any(|s| s.len() != g.rows.len())) {
        return u64::MAX;
    }
    let [incoming, after] = state;
    let mut first = 0;
    for ((&u, &a), &b) in g
        .uses
        .as_flattened()
        .iter()
        .zip(incoming.as_flattened())
        .zip(after.as_flattened())
    {
        first |= u;
        if CHECK && (a | b) != 0 {
            return u64::MAX;
        }
    }
    // @ref LLP 0046.039#revision — both controls carry across joins.
    // The second has four independent change accumulators.
    let broad = cfg!(feature = "broad");
    for pass in 1..=limit {
        let mut changes = [0; 4];
        #[cfg(feature = "region_cases")]
        {
            changes[0] = first;
        }
        let mut diff = first;
        first = 0;
        let mut previous = [0; 4];
        for i in (0..g.rows.len()).rev() {
            #[cfg(feature = "region_cases")]
            super::before(g, i, incoming, after, previous, changes);
            let [a, b, lo, hi] = g.rows[i];
            let get = |t: u32| {
                if t == u32::MAX {
                    [0; 4]
                } else {
                    incoming[(t / 4) as usize]
                }
            };
            let mut bits;
            let single = a != u32::MAX && b == u32::MAX && lo == hi;
            let adjacent = a as usize == 4 * (i + 1);
            if single && (!(CARRY || broad) || adjacent) {
                bits = if CARRY || broad { previous } else { get(a) };
                for j in 0..4 {
                    bits[j] &= !g.defs[i][j];
                }
            } else {
                bits = if broad && adjacent { previous } else { get(a) };
                if b != u32::MAX {
                    let other = get(b);
                    for j in 0..4 {
                        bits[j] |= other[j];
                    }
                }
                for j in 0..4 {
                    bits[j] &= !g.defs[i][j];
                }
                #[cfg(feature = "region_cases")]
                let seed = bits;
                for &[h, r] in &g.edges[(lo / 2) as usize..(hi / 2) as usize] {
                    let mut handler = get(h);
                    if r < 256 {
                        handler[(r / 64) as usize] &= !(1u64 << (r % 64));
                    }
                    for j in 0..4 {
                        bits[j] |= handler[j];
                    }
                }
                #[cfg(feature = "region_cases")]
                if hi != lo {
                    super::handlers(
                        &g.edges[(lo / 2) as usize..(hi / 2) as usize],
                        incoming,
                        seed,
                        bits,
                    );
                }
            }
            for j in 0..4 {
                previous[j] = bits[j] | g.uses[i][j];
                if (broad && CARRY) || cfg!(feature = "region_cases") {
                    changes[j] |= bits[j] ^ after[i][j];
                } else {
                    diff |= bits[j] ^ after[i][j];
                }
            }
            after[i] = bits;
            incoming[i] = previous;
            #[cfg(feature = "region_cases")]
            super::finish(g, i, incoming, after, previous, changes);
        }
        #[cfg(feature = "region_cases")]
        super::whole(
            g,
            pass,
            if diff == 0 && changes == [0; 4] {
                pass
            } else {
                0
            },
            incoming,
            after,
        );
        if diff == 0 && changes == [0; 4] {
            return pass;
        }
    }
    0
}

// @ref LLP 0046.044.000#revision — safe Rust with the same work as
// the hand control. Check all scratch, carry across any adjacent left
// edge, keep four change accumulators and process all rows uniformly.
pub fn scheduled(g: &Graph, state: &mut State, limit: u64) -> u64 {
    let n = g.rows.len();
    let [incoming, after] = state;
    if limit == u64::MAX || incoming.len() != n || after.len() != n || !g.valid() {
        return u64::MAX;
    }
    let mut dirty = [0; 4];
    let mut change = [0; 4];
    for ((u, x), y) in g.uses.iter().zip(incoming.iter()).zip(after.iter()) {
        for j in 0..4 {
            dirty[j] |= x[j] | y[j];
            change[j] |= u[j];
        }
    }
    if dirty != [0; 4] {
        return u64::MAX;
    }
    for pass in 1..=limit {
        let mut carry = [0; 4];
        for i in (0..n).rev() {
            let [a, b, lo, hi] = g.rows[i];
            if a as usize != 4 * (i + 1) {
                carry = if a == u32::MAX {
                    [0; 4]
                } else {
                    incoming[(a / 4) as usize]
                };
            }
            if b != u32::MAX {
                let right = incoming[(b / 4) as usize];
                for j in 0..4 {
                    carry[j] |= right[j];
                }
            }
            let mut bits = carry;
            for j in 0..4 {
                bits[j] &= !g.defs[i][j];
            }
            if lo != hi {
                for &[h, r] in &g.edges[(lo / 2) as usize..(hi / 2) as usize] {
                    let mut ex = incoming[(h / 4) as usize];
                    if r < 256 {
                        ex[(r / 64) as usize] &= !(1u64 << (r % 64));
                    }
                    for j in 0..4 {
                        bits[j] |= ex[j];
                    }
                }
            }
            for j in 0..4 {
                carry[j] = bits[j] | g.uses[i][j];
                change[j] |= bits[j] ^ after[i][j];
            }
            after[i] = bits;
            incoming[i] = carry;
        }
        if change == [0; 4] {
            return pass;
        }
        change = [0; 4];
    }
    0
}
