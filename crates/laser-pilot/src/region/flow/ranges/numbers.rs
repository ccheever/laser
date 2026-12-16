//! @ref LLP 0046.044.001#revision — inequalities between mathematical
//! u32 values. Registers holding cursors use positions in elements.
//! The zero node, view lengths and distances to ends have private slots.
pub(super) const ZERO: usize = 16;
pub(super) const MAX: i64 = u32::MAX as i64;
const N: usize = 17 + 8 + 16;

// Congruence modulo a power of two. Separate masks let two out-of-order
// bit tests establish an alignment. An unknown bit has neither mask set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bits {
    pub zero: u8,
    pub one: u8,
}
impl Bits {
    fn exact(value: i64) -> Self {
        Self {
            zero: !(value as u8),
            one: value as u8,
        }
    }
    fn common(self, b: Self) -> Self {
        Self {
            zero: self.zero & b.zero,
            one: self.one & b.one,
        }
    }
    // An inconsistent edge needs no facts. Keep the previous
    // overapproximation without manufacturing contradictory residues.
    pub fn refine(&mut self, zero: u8, one: u8) {
        if (self.zero | zero) & (self.one | one) == 0 {
            self.zero |= zero;
            self.one |= one;
        }
    }
    fn plus(self, k: i64) -> Self {
        if k == 0 {
            return self;
        }
        let known = self.zero | self.one;
        let mask = known & !known.wrapping_add(1);
        let one = self.one.wrapping_add(k as u8) & mask;
        Self {
            zero: mask & !one,
            one,
        }
    }
    pub fn residue(self, stride: usize) -> Option<usize> {
        let mask = stride.checked_sub(1)?;
        (stride.is_power_of_two() && usize::from(self.zero | self.one) & mask == mask)
            .then_some(usize::from(self.one) & mask)
    }
}

// d[i,j] bounds i-j from above. Even an untracked value lies in
// 0..=MAX. Forgetting every relation remains a valid overapproximation.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Numbers {
    n: usize,
    d: Vec<i64>,
    pub bits: [Bits; N],
}

impl Numbers {
    pub fn new(n: usize) -> Self {
        assert!(n <= N);
        let mut s = Self {
            n,
            d: vec![MAX; n * n],
            bits: [Bits::default(); N],
        };
        for j in 0..n {
            s.d[j * n + j] = 0;
            s.d[ZERO * n + j] = 0;
        }
        s.bits[ZERO] = Bits::exact(0);
        s
    }
    pub fn bound(&self, i: usize, j: usize) -> i64 {
        self.d[i * self.n + j]
    }
    pub fn min(&self, i: usize) -> i64 {
        -self.bound(ZERO, i)
    }
    pub fn max(&self, i: usize) -> i64 {
        self.bound(i, ZERO)
    }
    pub fn headroom(&self, i: usize) -> i64 {
        (0..self.n)
            .map(|j| -self.bound(i, j))
            .max()
            .unwrap()
            .max(MAX - self.max(i))
    }
    pub fn fixed(&self, i: usize, k: i64) -> bool {
        self.min(i) == k && self.max(i) == k
    }

    // Each edge adds at most a few inequalities. Relax paths through
    // the new edge. Missing transitive consequences cost precision only.
    pub fn limit(&mut self, a: usize, b: usize, k: i64) {
        if self.bound(a, b) <= k || self.bound(b, a) < -k {
            return;
        }
        for i in 0..self.n {
            let path = self.bound(i, a) + k;
            if path > MAX {
                continue;
            }
            for j in 0..self.n {
                let through = path + self.bound(b, j);
                let v = &mut self.d[i * self.n + j];
                *v = (*v).min(through.max(-MAX));
            }
        }
    }
    pub fn equal(&mut self, a: usize, b: usize) {
        self.limit(a, b, 0);
        self.limit(b, a, 0);
        let bits = Bits {
            zero: self.bits[a].zero | self.bits[b].zero,
            one: self.bits[a].one | self.bits[b].one,
        };
        if bits.zero & bits.one == 0 {
            self.bits[a] = bits;
            self.bits[b] = bits;
        }
    }
    pub fn different(&mut self, a: usize, b: usize) {
        let shared = self.bits[a].common(self.bits[b]);
        let step = 1i64 << (shared.zero | shared.one).trailing_ones();
        if self.bound(a, b) <= 0 {
            self.limit(a, b, -step);
        } else if self.bound(b, a) <= 0 {
            self.limit(b, a, -step);
        }
    }
    pub fn forget(&mut self, i: usize) {
        for j in 0..self.n {
            self.d[i * self.n + j] = MAX - self.min(j);
            self.d[j * self.n + i] = self.max(j);
        }
        self.d[i * self.n + i] = 0;
        self.bits[i] = Bits::default();
    }
    // Caller establishes no wrap before any exact shift of a node.
    pub fn assign(&mut self, i: usize, src: usize, k: i64) {
        let n = self.n;
        for j in 0..n {
            if i != j {
                self.d[i * n + j] = (self.d[src * n + j] + k).clamp(-MAX, MAX);
                self.d[j * n + i] = (self.d[j * n + src] - k).clamp(-MAX, MAX);
            }
        }
        self.bits[i] = self.bits[src].plus(k);
    }
    pub fn join(&mut self, b: &Self, widen: bool) {
        for (a, &other) in self.d.iter_mut().zip(&b.d) {
            if other > *a {
                *a = if widen && other > 0 { MAX } else { other };
            }
        }
        for (a, b) in self.bits.iter_mut().zip(b.bits) {
            *a = a.common(b)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_difference_and_wrap_margin_at_both_extremes() {
        for step in [1, 2, 4, 8, 16, 256] {
            let mut n = Numbers::new(18);
            n.bits[0].refine((step - 1) as u8, 0);
            n.bits[1].refine((step - 1) as u8, 0);
            n.limit(0, 1, 0);
            n.different(0, 1);
            assert_eq!(n.bound(0, 1), -step);
            assert_eq!(n.headroom(0), step);
            n.assign(0, 0, step);
            assert_eq!(n.bound(0, 1), 0);
            assert_eq!(n.headroom(0), 0);
            n.assign(0, ZERO, MAX - step);
            assert_eq!(n.headroom(0), step);
            n.assign(0, 0, step);
            assert!(n.fixed(0, MAX));
            assert_eq!(n.headroom(0), 0);
            n.assign(0, 0, -MAX);
            assert!(n.fixed(0, 0));
        }
    }

    #[test]
    fn every_known_low_bit_survives_the_concrete_addition() {
        for x in 0u8..=255 {
            for mask in 0u8..=255 {
                let mut a = Bits {
                    zero: !x & mask,
                    one: x & mask,
                };
                // An impossible edge must never produce conflicting masks.
                a.refine(x & mask, !x & mask);
                assert_eq!(a.one & a.zero, 0);
                for delta in [-255, -4, -1, 0, 1, 4, 255] {
                    let b = a.plus(delta);
                    let y = x.wrapping_add(delta as u8);
                    assert_eq!((b.zero & y) | (b.one & !y), 0);
                }
            }
        }
    }
}
