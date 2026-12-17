//! @ref LLP 0049.005#revision — every fact denotes the exact
//! minimum of a nonempty set of slice lengths. Copies retain the
//! value at assignment, independent of later writes to the source.
use super::*;
use IrStmt::{Assign, If, Let};
use PureExpr::{Binary, Local, SliceLen};
use std::collections::BTreeSet;

type Minimum = BTreeSet<LocalId>;

#[derive(Default)]
pub(super) struct Bounds(BTreeMap<LocalId, Minimum>);

impl Bounds {
    fn value(&self, e: &PureExpr) -> Result<Minimum> {
        match e {
            SliceLen { slice, .. } => Ok([*slice].into()),
            Local(id, U32, _) => self
                .0
                .get(id)
                .cloned()
                .ok_or_else(|| "unknown length local".into()),
            _ => Err("expected a view length or a known minimum".into()),
        }
    }

    // Consume only proven length operations. Other statements
    // must still be handled by the ordinary scalar projector.
    pub(super) fn record(&mut self, stmt: &IrStmt) -> Result<bool> {
        match stmt {
            Let { dst, value, .. } | Assign { dst, value, .. } if value.ty() == U32 => {
                self.0.insert(*dst, self.value(value)?);
            }
            If {
                cond: Binary { op, lhs, rhs, .. },
                then_body,
                else_body,
                ..
            } => {
                let (small, large) = match op {
                    BinOp::Lt => (lhs, rhs),
                    BinOp::Gt => (rhs, lhs),
                    _ => return Err("expected an unsigned length comparison".into()),
                };
                let [Assign { dst, value, .. }] = then_body.as_slice() else {
                    return Err("expected a single length assignment".into());
                };
                let other = match else_body.as_slice() {
                    [] => self.0.get(dst).cloned().ok_or("unknown prior length")?,
                    [
                        Assign {
                            dst: d, value: e, ..
                        },
                    ] if d == dst => self.value(e)?,
                    _ => return Err("unexpected effect in length comparison".into()),
                };
                let mut chosen = self.value(value)?;
                if chosen != self.value(small)? || other != self.value(large)? {
                    return Err("branch does not compute the smaller length".into());
                }
                chosen.extend(other);
                self.0.insert(*dst, chosen);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn check(&self, end: &PureExpr, views: &BTreeMap<LocalId, View>) -> Result<()> {
        let bound = self.value(end)?;
        if !bound.iter().eq(views.keys()) {
            return Err("loop must use the exact minimum of all view lengths".into());
        }
        Ok(())
    }
}
