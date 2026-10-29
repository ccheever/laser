//! Exact affine arithmetic over a rectangular domain of threadgroup IDs.
use super::check::{Failure, Work, error};
use crate::lowered::IndexOp;

pub(super) type Checked<T> = std::result::Result<T, Failure>;
pub(super) type Region = [[i64; 2]; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Affine {
    pub c: i128,
    pub a: [i128; 2],
}

impl Affine {
    pub fn constant(c: i64) -> Self {
        Self {
            c: c.into(),
            a: [0; 2],
        }
    }
    pub fn pid(axis: usize) -> Self {
        let mut a = [0; 2];
        a[axis] = 1;
        Self { c: 0, a }
    }
    pub fn normalize(mut self, region: Region) -> Checked<Self> {
        for (axis, [lo, hi]) in region.into_iter().enumerate() {
            if lo == hi {
                self.c = add(self.c, mul(self.a[axis], lo.into())?)?;
                self.a[axis] = 0;
            }
        }
        let (lo, hi) = self.range(region)?;
        if lo < i64::MIN.into() || hi > i64::MAX.into() {
            return Err(error(
                "E_CHECK_OVERFLOW",
                format!("index range [{lo}, {hi}] exceeds signed 64-bit MSL arithmetic"),
            ));
        }
        Ok(self)
    }
    pub fn range(self, region: Region) -> Checked<(i128, i128)> {
        let (mut lo, mut hi) = (self.c, self.c);
        for (axis, [l, h]) in region.into_iter().enumerate() {
            let (x, y) = (mul(self.a[axis], l.into())?, mul(self.a[axis], h.into())?);
            lo = add(lo, x.min(y))?;
            hi = add(hi, x.max(y))?;
        }
        Ok((lo, hi))
    }
    pub fn sum(self, rhs: Self) -> Checked<Self> {
        Ok(Self {
            c: add(self.c, rhs.c)?,
            a: [add(self.a[0], rhs.a[0])?, add(self.a[1], rhs.a[1])?],
        })
    }
    pub fn scale(self, k: i128) -> Checked<Self> {
        Ok(Self {
            c: mul(self.c, k)?,
            a: [mul(self.a[0], k)?, mul(self.a[1], k)?],
        })
    }
    pub fn difference(self, rhs: Self) -> Checked<Self> {
        self.sum(rhs.scale(-1)?)
    }
    pub fn as_constant(self) -> Option<i64> {
        if self.a == [0; 2] {
            i64::try_from(self.c).ok()
        } else {
            None
        }
    }
    pub fn split(self, region: Region) -> Failure {
        // Bisect only a dimension on which this expression actually depends.
        let axis = (0..2)
            .filter(|&d| self.a[d] != 0 && region[d][0] < region[d][1])
            .max_by_key(|&d| region[d][1] - region[d][0]);
        match axis {
            Some(axis) => Failure::Split(axis),
            None => error("E_CHECK_PATTERN", "expression cannot be resolved exactly"),
        }
    }
    pub fn apply(self, op: IndexOp, rhs: Self, region: Region) -> Checked<Self> {
        use IndexOp::*;
        let raw = match op {
            Add => self.sum(rhs)?,
            Sub => self.difference(rhs)?,
            Mul => match (self.as_constant(), rhs.as_constant()) {
                (Some(k), _) => rhs.scale(k.into())?,
                (_, Some(k)) => self.scale(k.into())?,
                _ => {
                    return Err(error(
                        "E_CHECK_PATTERN",
                        "non-affine multiplication in index",
                    ));
                }
            },
            Div | Rem => {
                let Some(d) = rhs.as_constant() else {
                    return Err(rhs.split(region));
                };
                if d <= 0 {
                    return Err(error(
                        "E_CHECK_PATTERN",
                        "index divisor must be a positive constant",
                    ));
                }
                let d = i128::from(d);
                let (lo, hi) = self.range(region)?;
                let q = if lo >= 0 {
                    self.floor_div(d, region)?
                } else if hi <= 0 {
                    self.scale(-1)?.floor_div(d, region)?.scale(-1)?
                } else if self.c % d == 0 && self.a.iter().all(|a| a % d == 0) {
                    Self {
                        c: self.c / d,
                        a: [self.a[0] / d, self.a[1] / d],
                    }
                } else {
                    return Err(self.split(region));
                };
                if op == Div {
                    q
                } else {
                    self.difference(q.scale(d)?)?
                }
            }
            Less | GreaterEqual => {
                let delta = self.difference(rhs)?;
                let (lo, hi) = delta.range(region)?;
                let less = if hi < 0 {
                    true
                } else if lo >= 0 {
                    false
                } else {
                    return Err(delta.split(region));
                };
                Self::constant(i64::from(if op == Less { less } else { !less }))
            }
            And => {
                let (a, b) = (self.truth(region)?, rhs.truth(region)?);
                Self::constant(i64::from(a && b))
            }
            BitAnd | BitOr | ShiftLeft | ShiftRight => {
                return Err(error(
                    "E_CHECK_PATTERN",
                    "bit operations are data operations, not affine indices",
                ));
            }
        };
        raw.normalize(region)
    }
    fn floor_div(self, d: i128, region: Region) -> Checked<Self> {
        let mut quotient = Self {
            c: self.c.div_euclid(d),
            a: [self.a[0].div_euclid(d), self.a[1].div_euclid(d)],
        };
        let remainder = self.difference(quotient.scale(d)?)?;
        let (lo, hi) = remainder.range(region)?;
        let (lo, hi) = (lo.div_euclid(d), hi.div_euclid(d));
        if lo != hi {
            return Err(remainder.split(region));
        }
        quotient.c = add(quotient.c, lo)?;
        Ok(quotient)
    }
    pub fn truth(self, region: Region) -> Checked<bool> {
        let (lo, hi) = self.range(region)?;
        if lo == 0 && hi == 0 {
            Ok(false)
        } else if lo > 0 || hi < 0 {
            Ok(true)
        } else {
            Err(self.split(region))
        }
    }
    /// Exact existence of a*x + b*y + c = 0 in the finite rectangle. Enumerate
    /// the shorter axis, then solve the other axis by exact divisibility.
    pub fn has_zero(self, region: Region, work: &mut Work) -> Checked<bool> {
        let (lo, hi) = self.range(region)?;
        if lo > 0 || hi < 0 {
            return Ok(false);
        }
        if self.a == [0; 2] {
            return Ok(self.c == 0);
        }
        let outer = if self.a[0] == 0 {
            0
        } else if self.a[1] == 0 {
            1
        } else if region[0][1] - region[0][0] <= region[1][1] - region[1][0] {
            0
        } else {
            1
        };
        let inner = 1 - outer;
        let [start, end] = if self.a[outer] == 0 {
            [region[outer][0]; 2]
        } else {
            region[outer]
        };
        for x in start..=end {
            work.tick(1)?;
            let c = add(self.c, mul(self.a[outer], x.into())?)?;
            if self.a[inner] == 0 {
                if c == 0 {
                    return Ok(true);
                }
            } else if (-c) % self.a[inner] == 0 {
                let y = (-c) / self.a[inner];
                if i128::from(region[inner][0]) <= y && y <= i128::from(region[inner][1]) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

fn add(a: i128, b: i128) -> Checked<i128> {
    a.checked_add(b).ok_or_else(overflow)
}
fn mul(a: i128, b: i128) -> Checked<i128> {
    a.checked_mul(b).ok_or_else(overflow)
}
fn overflow() -> Failure {
    error("E_CHECK_OVERFLOW", "exact checker arithmetic exceeds i128")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_quotients_remainders_and_aliases_match_exhaustive_integer_oracle() {
        let region = [[0, 3], [1, 4]];
        let mut work = Work::for_test(1_000_000);
        for c in -9..=9 {
            for a in -4..=4 {
                for b in -4..=4 {
                    let value = Affine { c, a: [a, b] };
                    let mut zero = false;
                    for x in 0..=3 {
                        for y in 1..=4 {
                            zero |= c + a * x + b * y == 0;
                        }
                    }
                    assert_eq!(value.has_zero(region, &mut work).ok(), Some(zero));
                    for d in 1..=5 {
                        for op in [IndexOp::Div, IndexOp::Rem] {
                            match value.apply(op, Affine::constant(d), region) {
                                Ok(result) => {
                                    for x in 0..=3 {
                                        for y in 1..=4 {
                                            let input = c + a * x + b * y;
                                            let expected = if op == IndexOp::Div {
                                                input / i128::from(d)
                                            } else {
                                                input % i128::from(d)
                                            };
                                            assert_eq!(
                                                result.c + result.a[0] * x + result.a[1] * y,
                                                expected
                                            );
                                        }
                                    }
                                }
                                Err(Failure::Split(axis)) => assert!(axis < 2),
                                Err(Failure::Reject(e)) => panic!("{e}"),
                            }
                        }
                    }
                }
            }
        }
    }
}
