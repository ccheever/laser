//! Pure-Rust type-safe Integer Tight-Closed Octagon Abstract Domain (`LLP 0013.002 §1, §4.1`).
//!
//! Represents conjunctions of `±x_i ± x_j <= c` using a `2N × 2N` coherent `i128` matrix
//! (`v_i+ = 2*i`, `v_i- = 2*i + 1`, bar involution `i ^ 1`) with two distinct Rust types:
//! - `UnclosedOctagon` (`M+_⊥`): holds widened iterates during loop fixpoint iteration.
//! - `ClosedOctagon` (`M•_⊥`): tightly closed over `Z`, canonical for projections, joins,
//!   and entailment checks.
//!
//! Because `widen(&UnclosedOctagon, &ClosedOctagon) -> UnclosedOctagon` never closes the
//! left/widened iterate, Miné's Fig. 10 widening-breaks-closure non-termination bug is
//! statically unrepresentable!
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — Octagon newtypes
//! @ref LLP 0013.002#1-miné--the-octagon-abstract-domain-arxivcs0703084v2 — tight closure & widening

pub const INF: i128 = 1i128 << 100;
const INF_HALF: i128 = INF / 2;
const BOUND_CLAMP: i128 = INF / 8;

/// Unclosed coherent `2N × 2N` Octagon matrix (used strictly for loop widening iterates).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnclosedOctagon {
    n: usize,
    bottom: bool,
    /// `2n * 2n` coherent matrix (`m[i * 2n + j] = c` means `v_j - v_i <= c` in Miné's convention,
    /// where `2k` represents `+x_k` and `2k+1` represents `-x_k`).
    m: Vec<i128>,
}

/// Integer tight-closed coherent `2N × 2N` Octagon matrix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedOctagon {
    n: usize,
    bottom: bool,
    m: Vec<i128>,
}

impl UnclosedOctagon {
    pub fn from_closed(c: ClosedOctagon) -> Self {
        Self {
            n: c.n,
            bottom: c.bottom,
            m: c.m,
        }
    }

    pub fn is_bottom(&self) -> bool {
        self.bottom
    }

    /// Miné Theorem 8.2 widening: close ONLY the right operand, NEVER close the result!
    pub fn widen(&self, next: &ClosedOctagon) -> Self {
        debug_assert_eq!(self.n, next.n);
        if self.bottom {
            return Self::from_closed(next.clone());
        }
        if next.bottom {
            return self.clone();
        }
        let dim = 2 * self.n;
        let mut m = vec![INF; dim * dim];
        for idx in 0..(dim * dim) {
            let a = self.m[idx];
            let b = next.m[idx];
            m[idx] = if b <= a { a } else { INF };
        }
        Self {
            n: self.n,
            bottom: false,
            m,
        }
    }

    /// Close a fresh copy for entering loop bodies or checking fixpoint stabilization
    /// without mutating the unclosed widening iterate.
    pub fn close_copy(&self) -> ClosedOctagon {
        let mut c = ClosedOctagon {
            n: self.n,
            bottom: self.bottom,
            m: self.m.clone(),
        };
        c.tight_close();
        c
    }
}

impl ClosedOctagon {
    /// @ref LLP 0043.012.002#revision — retain the old measure across a
    /// speculative body pass. The added dimension never escapes the pass.
    pub(crate) fn with_snapshot(&self, var: usize) -> Self {
        if self.bottom {
            return Self::bottom(self.n + 1);
        }
        let mut copy = Self::top(self.n + 1);
        let width = 2 * self.n;
        for (src, dst) in self.m.chunks(width).zip(copy.m.chunks_mut(width + 2)) {
            dst[..width].copy_from_slice(src);
        }
        copy.add_eq_offset(self.n, var, 0);
        copy
    }

    pub fn top(n: usize) -> Self {
        let dim = 2 * n;
        let mut m = vec![INF; dim * dim];
        for i in 0..dim {
            m[i * dim + i] = 0;
        }
        Self {
            n,
            bottom: false,
            m,
        }
    }

    pub fn bottom(n: usize) -> Self {
        Self {
            n,
            bottom: true,
            m: Vec::new(),
        }
    }

    pub fn is_bottom(&self) -> bool {
        self.bottom
    }

    pub fn vars(&self) -> usize {
        self.n
    }

    #[inline]
    fn idx(&self, i: usize, j: usize) -> usize {
        i * (2 * self.n) + j
    }

    #[inline]
    fn get_raw(&self, i: usize, j: usize) -> i128 {
        self.m[self.idx(i, j)]
    }

    #[inline]
    fn set_coherent(&mut self, i: usize, j: usize, c: i128) -> bool {
        let c = c.clamp(-BOUND_CLAMP, BOUND_CLAMP);
        let a = self.idx(i, j);
        let b = self.idx(j ^ 1, i ^ 1);
        let mut changed = false;
        if c < self.m[a] {
            self.m[a] = c;
            changed = true;
        }
        if c < self.m[b] {
            self.m[b] = c;
            changed = true;
        }
        changed
    }

    /// Incremental `O(N^2)` shortest-path + tightening closure after tightening edge `(p, q)` and
    /// its coherent dual `(q^1, p^1)` on an ALREADY tightly closed octagon (Miné Fig. 8)!
    fn incremental_tight_close(&mut self, p: usize, q: usize) {
        let dim = 2 * self.n;
        let edges = [(p, q), (q ^ 1, p ^ 1)];
        for (u, v) in edges {
            let w_uv = self.m[u * dim + v];
            if w_uv >= INF_HALF {
                continue;
            }
            // Any shortest path improved by edge (u -> v) has form i -> u -> v -> j.
            for i in 0..dim {
                let d_iu = self.m[i * dim + u];
                if d_iu >= INF_HALF {
                    continue;
                }
                let base = d_iu + w_uv;
                let row_i = i * dim;
                let row_v = v * dim;
                for j in 0..dim {
                    let d_vj = self.m[row_v + j];
                    if d_vj < INF_HALF {
                        let cand = base + d_vj;
                        if cand < self.m[row_i + j] {
                            self.m[row_i + j] = cand;
                        }
                    }
                }
            }
        }
        // Check negative cycles + integer tightening (`m[i, i^1] = 2 * floor(m[i, i^1] / 2)`) + strengthening!
        for i in 0..dim {
            if self.m[i * dim + i] < 0 {
                self.bottom = true;
                self.m.clear();
                return;
            }
        }
        for i in 0..dim {
            let ii_bar = i * dim + (i ^ 1);
            let v = self.m[ii_bar];
            if v < INF_HALF {
                self.m[ii_bar] = v.div_euclid(2) * 2;
            }
        }
        // Single O(N^2) strengthening sweep (`m[i, j] = min(m[i, j], (m[i, i^1] + m[j^1, j]) / 2)`).
        for i in 0..dim {
            let mi = self.m[i * dim + (i ^ 1)];
            if mi >= INF_HALF {
                continue;
            }
            let row_i = i * dim;
            for j in 0..dim {
                let mj = self.m[(j ^ 1) * dim + j];
                if mj < INF_HALF {
                    let s = (mi + mj).div_euclid(2);
                    if s < self.m[row_i + j] {
                        self.m[row_i + j] = s;
                    }
                }
            }
        }
        for i in 0..dim {
            if self.m[i * dim + i] < 0 {
                self.bottom = true;
                self.m.clear();
                return;
            }
            let opp = self.m[i * dim + (i ^ 1)];
            let opp2 = self.m[(i ^ 1) * dim + i];
            if opp < INF_HALF && opp2 < INF_HALF && opp + opp2 < 0 {
                self.bottom = true;
                self.m.clear();
                return;
            }
        }
    }

    /// Exact integer interval `[lo, hi]` for variable `x` (`LLP 0013.002` Theorem 6).
    /// Encoding: `x <= c` is `(+x) - (-x) <= 2c` -> `m[2x+1, 2x] = 2c`;
    /// `x >= c` is `(-x) - (+x) <= -2c` -> `m[2x, 2x+1] = -2c`.
    pub fn bounds(&self, x: usize) -> (Option<i128>, Option<i128>) {
        if self.bottom || x >= self.n {
            return (None, None);
        }
        let hi_raw = self.get_raw(2 * x + 1, 2 * x);
        let lo_raw = self.get_raw(2 * x, 2 * x + 1);
        let hi = (hi_raw < INF_HALF).then(|| hi_raw.div_euclid(2));
        let lo = (lo_raw < INF_HALF).then(|| -lo_raw.div_euclid(2));
        (lo, hi)
    }

    /// Upper bound on `x - y <= c` (i.e. `(+x) - (+y) <= c` stored at `m[2y, 2x]`).
    pub fn diff_upper(&self, x: usize, y: usize) -> Option<i128> {
        if self.bottom || x >= self.n || y >= self.n {
            return None;
        }
        let v = self.get_raw(2 * y, 2 * x);
        (v < INF_HALF).then_some(v)
    }

    /// Upper bound on `x + y <= c` (i.e. `(+x) - (-y) <= c` stored at `m[2y+1, 2x]`).
    pub fn sum_upper(&self, x: usize, y: usize) -> Option<i128> {
        if self.bottom || x >= self.n || y >= self.n {
            return None;
        }
        let v = self.get_raw(2 * y + 1, 2 * x);
        (v < INF_HALF).then_some(v)
    }

    /// Conjoin `x <= c`.
    pub fn add_upper(&mut self, x: usize, c: i128) {
        if self.bottom || x >= self.n {
            return;
        }
        if self.set_coherent(2 * x + 1, 2 * x, c.saturating_mul(2)) {
            self.incremental_tight_close(2 * x + 1, 2 * x);
        }
    }

    /// Conjoin `x >= c`.
    pub fn add_lower(&mut self, x: usize, c: i128) {
        if self.bottom || x >= self.n {
            return;
        }
        if self.set_coherent(2 * x, 2 * x + 1, (-c).saturating_mul(2)) {
            self.incremental_tight_close(2 * x, 2 * x + 1);
        }
    }

    /// Conjoin `lo <= x <= hi`.
    pub fn add_range(&mut self, x: usize, lo: i128, hi: i128) {
        if self.bottom || x >= self.n {
            return;
        }
        if self.set_coherent(2 * x, 2 * x + 1, (-lo).saturating_mul(2)) {
            self.incremental_tight_close(2 * x, 2 * x + 1);
        }
        if !self.bottom && self.set_coherent(2 * x + 1, 2 * x, hi.saturating_mul(2)) {
            self.incremental_tight_close(2 * x + 1, 2 * x);
        }
    }

    /// Conjoin `x - y <= c` (`(+x) - (+y) <= c`).
    pub fn add_diff(&mut self, x: usize, y: usize, c: i128) {
        if self.bottom || x >= self.n || y >= self.n {
            return;
        }
        if x == y {
            if c < 0 {
                self.bottom = true;
                self.m.clear();
            }
            return;
        }
        if self.set_coherent(2 * y, 2 * x, c) {
            self.incremental_tight_close(2 * y, 2 * x);
        }
    }

    /// Conjoin `x + y <= c` (`(+x) - (-y) <= c`).
    pub fn add_sum_upper(&mut self, x: usize, y: usize, c: i128) {
        if self.bottom || x >= self.n || y >= self.n {
            return;
        }
        if x == y {
            self.add_upper(x, c.div_euclid(2));
            return;
        }
        if self.set_coherent(2 * y + 1, 2 * x, c) {
            self.incremental_tight_close(2 * y + 1, 2 * x);
        }
    }

    /// Conjoin `x == y + c`.
    pub fn add_eq_offset(&mut self, x: usize, y: usize, c: i128) {
        if self.bottom || x >= self.n || y >= self.n {
            return;
        }
        if self.set_coherent(2 * y, 2 * x, c) {
            self.incremental_tight_close(2 * y, 2 * x);
        }
        if !self.bottom && self.set_coherent(2 * x, 2 * y, -c) {
            self.incremental_tight_close(2 * x, 2 * y);
        }
    }

    /// Exact `O(N)` invertible increment `x <- x + c` (preserves tight closure!).
    pub fn assign_increment(&mut self, x: usize, c: i128) {
        if self.bottom || x >= self.n || c == 0 {
            return;
        }
        let dim = 2 * self.n;
        let xp = 2 * x;
        let xm = 2 * x + 1;
        for j in 0..dim {
            if j == xp || j == xm {
                continue;
            }
            // Outgoing from +x: v_j - (+x') = v_j - (+x) - c
            let i1 = self.idx(xp, j);
            if self.m[i1] < INF_HALF {
                self.m[i1] -= c;
            }
            // Outgoing from -x: v_j - (-x') = v_j - (-x) + c
            let i2 = self.idx(xm, j);
            if self.m[i2] < INF_HALF {
                self.m[i2] += c;
            }
            // Incoming to +x: (+x') - v_j = (+x) - v_j + c
            let i3 = self.idx(j, xp);
            if self.m[i3] < INF_HALF {
                self.m[i3] += c;
            }
            // Incoming to -x: (-x') - v_j = (-x) - v_j - c
            let i4 = self.idx(j, xm);
            if self.m[i4] < INF_HALF {
                self.m[i4] -= c;
            }
        }
        // Unary bounds: 2x' <= 2x + 2c and -2x' <= -2x - 2c
        let u_hi = self.idx(xm, xp);
        if self.m[u_hi] < INF_HALF {
            self.m[u_hi] += 2 * c;
        }
        let u_lo = self.idx(xp, xm);
        if self.m[u_lo] < INF_HALF {
            self.m[u_lo] -= 2 * c;
        }
    }

    /// Forget all constraints involving `x`. Because `self` is already tightly closed,
    /// transitive constraints routed through `x` are already preserved in other cells!
    pub fn forget(&mut self, x: usize) {
        if self.bottom || x >= self.n {
            return;
        }
        let dim = 2 * self.n;
        let xp = 2 * x;
        let xm = 2 * x + 1;
        for i in 0..dim {
            self.m[xp * dim + i] = if i == xp { 0 } else { INF };
            self.m[xm * dim + i] = if i == xm { 0 } else { INF };
            self.m[i * dim + xp] = if i == xp { 0 } else { INF };
            self.m[i * dim + xm] = if i == xm { 0 } else { INF };
        }
    }

    /// Optimal join (`self ∨ other`). Per Miné Theorem 7.3, joining two tightly closed
    /// octagons stays tightly closed — zero `O(N^3)` re-closure needed!
    pub fn join(&self, other: &Self) -> Self {
        debug_assert_eq!(self.n, other.n);
        if self.bottom {
            return other.clone();
        }
        if other.bottom {
            return self.clone();
        }
        let dim = 2 * self.n;
        let mut m = vec![INF; dim * dim];
        for idx in 0..(dim * dim) {
            m[idx] = self.m[idx].max(other.m[idx]);
        }
        Self {
            n: self.n,
            bottom: false,
            m,
        }
    }

    /// Exact inclusion check `D(self) ⊆ D(other)` (`m_self <= m_other` pointwise, Theorem 5).
    pub fn is_included_in(&self, other: &Self) -> bool {
        debug_assert_eq!(self.n, other.n);
        if self.bottom {
            return true;
        }
        if other.bottom {
            return false;
        }
        self.m.iter().zip(other.m.iter()).all(|(&a, &b)| a <= b)
    }

    /// `O(N^3)` Integer Tight Closure (Miné HOSC 2006 / BHZ 2009):
    /// 1. 5-way coherent shortest-path closure over variable pairs `(2k, 2k+1)`.
    /// 2. Integer unary tightening `m[i, i^1] <- 2 * floor(m[i, i^1] / 2)` + integer emptiness
    ///    check `m[i, i^1] + m[i^1, i] < 0` (catches Fig. 6's `(3/2, 3/2)` empty integer octagon!).
    /// 3. Strengthening `m[i, j] = min(m[i, j], m[i, i^1]/2 + m[j^1, j]/2)`.
    pub fn tight_close(&mut self) {
        if self.bottom || self.n == 0 {
            return;
        }
        let dim = 2 * self.n;
        for k in 0..self.n {
            let k0 = 2 * k;
            let k1 = 2 * k + 1;
            let u01 = self.m[k0 * dim + k1];
            let u10 = self.m[k1 * dim + k0];
            for i in 0..dim {
                let ik0 = self.m[i * dim + k0];
                let ik1 = self.m[i * dim + k1];
                if ik0 >= INF_HALF && ik1 >= INF_HALF {
                    continue;
                }
                for j in 0..dim {
                    let mut best = self.m[i * dim + j];
                    let k0j = self.m[k0 * dim + j];
                    let k1j = self.m[k1 * dim + j];
                    if ik0 < INF_HALF && k0j < INF_HALF {
                        best = best.min(ik0 + k0j);
                    }
                    if ik1 < INF_HALF && k1j < INF_HALF {
                        best = best.min(ik1 + k1j);
                    }
                    if ik0 < INF_HALF && u01 < INF_HALF && k1j < INF_HALF {
                        best = best.min(ik0 + u01 + k1j);
                    }
                    if ik1 < INF_HALF && u10 < INF_HALF && k0j < INF_HALF {
                        best = best.min(ik1 + u10 + k0j);
                    }
                    self.m[i * dim + j] = best;
                }
            }
        }

        // Check negative diagonal & tighten unary integer bounds.
        for i in 0..dim {
            if self.m[i * dim + i] < 0 {
                self.bottom = true;
                self.m.clear();
                return;
            }
            let u = self.m[i * dim + (i ^ 1)];
            if u < INF_HALF {
                self.m[i * dim + (i ^ 1)] = 2 * u.div_euclid(2);
            }
        }
        // Integer emptiness check: `2x <= 2a` and `-2x <= -2b` with `2a - 2b < 0`.
        for x in 0..self.n {
            let lo_neg = self.m[(2 * x) * dim + (2 * x + 1)];
            let hi_pos = self.m[(2 * x + 1) * dim + (2 * x)];
            if lo_neg < INF_HALF && hi_pos < INF_HALF && lo_neg + hi_pos < 0 {
                self.bottom = true;
                self.m.clear();
                return;
            }
        }

        // Strengthening step `S+` over exact integer halves.
        for i in 0..dim {
            let ui = self.m[i * dim + (i ^ 1)];
            if ui >= INF_HALF {
                continue;
            }
            let half_i = ui.div_euclid(2);
            for j in 0..dim {
                let uj = self.m[(j ^ 1) * dim + j];
                if uj >= INF_HALF {
                    continue;
                }
                let cand = half_i + uj.div_euclid(2);
                if cand < self.m[i * dim + j] {
                    self.m[i * dim + j] = cand;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_mine_fig6_empty_integer_octagon() {
        // { v1 - v0 <= 0, v0 + v1 <= 3, 2*v1 >= 3 } -> only real solution is (3/2, 3/2) -> EMPTY over Z!
        let mut o = ClosedOctagon::top(2);
        o.add_diff(1, 0, 0); // v1 - v0 <= 0
        o.add_sum_upper(0, 1, 3); // v0 + v1 <= 3
        o.add_lower(1, 2); // actually 2*v1 >= 3 means m[2, 3] = -3:
        let mut o2 = ClosedOctagon::top(2);
        o2.add_diff(1, 0, 0);
        o2.add_sum_upper(0, 1, 3);
        o2.set_coherent(2, 3, -3); // -2*v1 <= -3 => v1 >= 3/2 => tightened to v1 >= 2
        o2.tight_close();
        assert!(o2.is_bottom(), "integer tight closure must catch Fig. 6 empty octagon");
        assert!(o.is_bottom());
    }

    #[test]
    fn widening_terminates_without_closing_left_operand() {
        let mut init = ClosedOctagon::top(2);
        init.add_range(0, 0, 0); // i = 0
        init.add_range(1, 0, 100); // n in [0, 100]
        let mut wide = UnclosedOctagon::from_closed(init);
        for _ in 0..5 {
            let mut body = wide.close_copy();
            body.add_diff(0, 1, -1); // i < n
            body.assign_increment(0, 1); // i += 1
            let next_wide = wide.widen(&body);
            let stab = next_wide.close_copy().is_included_in(&wide.close_copy());
            wide = next_wide;
            if stab {
                break;
            }
        }
        let final_c = wide.close_copy();
        assert_eq!(final_c.bounds(0).0, Some(0));
    }
}
