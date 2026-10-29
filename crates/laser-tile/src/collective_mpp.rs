//! MPP's synchronous, full-K tensor contract and its clipped memory effects.
use crate::check::{Failure, error};
use crate::check_affine::Checked;
use crate::collective::{CollectiveOperation, Footprint, Participants};
use crate::lowered::*;
use crate::{Access, ElementType};

#[cfg(test)]
#[path = "mpp_check_tests.rs"]
mod tests;

pub(crate) fn operation(instruction: &Instruction) -> CollectiveOperation<'_> {
    let Instruction::CooperativeMatmul {
        lhs,
        rhs,
        accumulator,
        result,
        ..
    } = instruction
    else {
        unreachable!("MPP adapter requires CooperativeMatmul")
    };
    let mut footprints = vec![footprint(lhs, Access::Read), footprint(rhs, Access::Read)];
    if let Some(initial) = accumulator {
        footprints.push(footprint(initial, Access::Read));
    }
    footprints.push(footprint(result, Access::Write));
    CollectiveOperation {
        participants: Participants::SimdGroupSet { first: 0, count: 4 },
        footprints,
    }
}

fn invalid(message: impl Into<String>) -> Failure {
    error("E_CHECK_COLLECTIVE", message)
}

// @ref LLP 0010#574-if-the-tile-compiler-is-built — validate the actual final
// regions, including unreachable nodes; the printer consumes these same values.
pub(crate) fn validate(
    program: &ThreadgroupProgram,
    instruction: &Instruction,
    mut uniform_origin: impl FnMut(&Expression) -> Checked<()>,
) -> Checked<()> {
    let Instruction::CooperativeMatmul {
        simdgroups,
        lhs,
        rhs,
        accumulator,
        result,
    } = instruction
    else {
        unreachable!("MPP validation requires CooperativeMatmul")
    };
    if *simdgroups != 4 {
        return Err(invalid("MPP requires exactly four SIMD groups"));
    }
    let [m, k] = lhs.shape;
    let n = rhs.shape[1];
    if rhs.shape[0] != k
        || result.shape != [m, n]
        || accumulator.as_ref().is_some_and(|a| a.shape != [m, n])
        || !m.is_multiple_of(8)
        || !n.is_multiple_of(8)
        || !(m.is_multiple_of(16) || n.is_multiple_of(16))
    {
        return Err(invalid(
            "MPP requires matching M/N/K and supported M/N tile extents",
        ));
    }
    if lhs.origin[1] != Expression::Int(0)
        || rhs.origin[0] != Expression::Int(0)
        || lhs.bounds[1] != k
        || rhs.bounds[0] != k
    {
        return Err(invalid("MPP requires full K with literal zero K origins"));
    }
    if !matches!(lhs.element, ElementType::F16 | ElementType::BF16)
        || !matches!(rhs.element, ElementType::F16 | ElementType::BF16)
        || result.element != ElementType::F32
        || accumulator
            .as_ref()
            .is_some_and(|a| a.element != ElementType::F32)
    {
        return Err(invalid(
            "MPP requires fp16/bf16 inputs and fp32 accumulation/output",
        ));
    }
    for region in [lhs.as_ref(), rhs.as_ref()]
        .into_iter()
        .chain(accumulator.as_deref())
        .chain([result.as_ref()])
    {
        if region
            .bounds
            .into_iter()
            .chain(region.shape)
            .any(|v| v == 0 || v > i32::MAX as usize)
        {
            return Err(invalid(
                "MPP tensor dimensions must be positive signed-i32 values",
            ));
        }
        match region.space {
            MemorySpace::Device => {
                let b = program
                    .device_buffers
                    .iter()
                    .find(|b| b.name == region.buffer)
                    .ok_or_else(|| {
                        invalid(format!(
                            "{}: MPP device region has wrong memory space",
                            region.buffer
                        ))
                    })?;
                if b.element != region.element {
                    return Err(invalid(format!(
                        "{}: MPP device element type mismatch",
                        region.buffer
                    )));
                }
                if b.shape != region.bounds {
                    return Err(error(
                        "E_CHECK_BOUNDS",
                        format!(
                            "{}: MPP bounds differ from device allocation",
                            region.buffer
                        ),
                    ));
                }
            }
            MemorySpace::Threadgroup => {
                let b = program
                    .threadgroup_buffers
                    .iter()
                    .find(|b| b.name == region.buffer)
                    .ok_or_else(|| {
                        invalid(format!(
                            "{}: MPP threadgroup region has wrong memory space",
                            region.buffer
                        ))
                    })?;
                if b.element != ScalarType::storage(region.element) {
                    return Err(invalid(format!(
                        "{}: MPP threadgroup storage type mismatch",
                        region.buffer
                    )));
                }
                if region.bounds[0].checked_mul(region.bounds[1]) != Some(b.len) {
                    return Err(error(
                        "E_CHECK_BOUNDS",
                        format!(
                            "{}: MPP bounds differ from threadgroup allocation",
                            region.buffer
                        ),
                    ));
                }
            }
        }
        for origin in &region.origin {
            uniform_origin(origin)?;
        }
    }
    Ok(())
}

fn footprint(region: &TensorRegion, access: Access) -> Footprint<'_> {
    Footprint {
        buffer: region.buffer.as_str(),
        offset: &Expression::Int(0),
        rows: region.shape[0],
        columns: region.shape[1],
        stride: region.bounds[1],
        element: ScalarType::storage(region.element),
        access,
        clipping: Some(region),
    }
}
