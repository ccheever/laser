//! Two-dimensional clipping before flattening: a masked column must never wrap
//! into the next row. Only far edges clip; tensor origins must be in bounds.
use super::*;
use crate::collective::Footprint;

impl Executor<'_> {
    pub(super) fn clipped_footprint(
        &mut self,
        footprint: &Footprint<'_>,
        region: &TensorRegion,
        participants: &[usize],
        lanes: &[Locals],
        owner: Owner,
        site: &str,
    ) -> Checked<()> {
        let first = participants[0];
        let origin = [
            self.index(&region.origin[0], first, &lanes[first])?,
            self.index(&region.origin[1], first, &lanes[first])?,
        ];
        for &tid in &participants[1..] {
            for (axis, expected) in origin.iter().enumerate() {
                if self.index(&region.origin[axis], tid, &lanes[tid])? != *expected {
                    return Err(error(
                        "E_CHECK_COLLECTIVE",
                        "MPP participants disagree about tensor origin",
                    ));
                }
            }
        }
        let mut extent = region.shape;
        for axis in 0..2 {
            let (lo, hi) = origin[axis].range(self.region)?;
            let bound = region.bounds[axis] as i128;
            if lo < 0 || hi >= bound {
                return Err(error(
                    "E_CHECK_BOUNDS",
                    format!(
                        "{}: tensor origin axis {axis} range [{lo}, {hi}] outside [0, {bound})",
                        region.buffer
                    ),
                ));
            }
            if hi + region.shape[axis] as i128 - 1 > i32::MAX as i128 {
                return Err(error(
                    "E_CHECK_OVERFLOW",
                    "MPP tensor coordinates exceed signed i32",
                ));
            }
            if hi + region.shape[axis] as i128 > bound {
                if lo != hi {
                    return Err(origin[axis].split(self.region));
                }
                extent[axis] = (bound - lo) as usize;
            }
        }
        let offset = origin[0].scale(region.bounds[1] as i128)?.sum(origin[1])?;
        for row in 0..extent[0] {
            for col in 0..extent[1] {
                let delta = row as i128 * region.bounds[1] as i128 + col as i128;
                let address = offset.sum(Affine {
                    c: delta,
                    a: [0; 2],
                })?;
                self.access(footprint.buffer, address, footprint.access, owner, site)?;
            }
        }
        Ok(())
    }
}
