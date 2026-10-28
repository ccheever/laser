//! Alignment obligations for the register vector load printer.
use crate::ElementType;
use crate::check::error;
use crate::check_affine::{Affine, Checked, Region};
use crate::gemv_ir::Numeric;
use crate::lowered::{Expression, IndexOp};

pub(crate) fn alignment(
    n: &Numeric,
    region: Region,
    mut index: impl FnMut(&Expression) -> Checked<Affine>,
) -> Checked<()> {
    let (offset, units) = match n {
        Numeric::HalfLoad { index, .. } => (index, 2),
        Numeric::Load4 {
            index,
            element: ElementType::F32,
            ..
        } => (index, 4),
        _ => return Ok(()),
    };
    let remainder = index(offset)?.apply(IndexOp::Rem, Affine::constant(units), region)?;
    if remainder.range(region)? != (0, 0) {
        return Err(error(
            "E_CHECK_ALIGNMENT",
            format!("vector/half load offset is not aligned to {units} storage elements"),
        ));
    }
    Ok(())
}

pub(crate) fn index32(value: Affine, region: Region) -> Checked<Affine> {
    let (lo, hi) = value.range(region)?;
    if lo < 0 || hi > u32::MAX as i128 {
        return Err(error(
            "E_CHECK_OVERFLOW",
            format!("narrowed index range [{lo}, {hi}] exceeds u32"),
        ));
    }
    Ok(value)
}
