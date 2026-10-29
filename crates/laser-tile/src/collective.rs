//! The checker-facing contract for synchronous vendor collective operations.
//! Add an instruction's participants and complete footprints here when adding
//! its direct MSL printer. No collective is inferred from scalar memory nodes.
use crate::Access;
use crate::lowered::{Expression, Instruction, MatrixElement, ScalarType, TensorRegion};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Participants {
    /// One operation per active, complete 32-lane SIMD group.
    SimdGroup,
    /// One operation shared by this contiguous set of complete SIMD groups.
    SimdGroupSet { first: usize, count: usize },
}

/// Element indices in the named buffer: offset + row * stride + column.
/// The storage width must match `element`; footprints do not silently cast
/// units. All memory effects, including accumulators, must be declared.
#[derive(Clone, Debug)]
pub struct Footprint<'a> {
    pub buffer: &'a str,
    pub offset: &'a Expression,
    pub rows: usize,
    pub columns: usize,
    pub stride: usize,
    pub element: ScalarType,
    pub access: Access,
    /// A tensor uses two origin coordinates and clips each axis to its bounds
    /// before flattening. In that case `offset` is zero; origins live here.
    pub clipping: Option<&'a TensorRegion>,
}

#[derive(Clone, Debug)]
pub struct CollectiveOperation<'a> {
    pub participants: Participants,
    pub footprints: Vec<Footprint<'a>>,
}

/// Exhaustively adapt existing collective instructions. The default arm is
/// scalar/control IR; a new vendor instruction must be added to this adapter.
pub fn operation(instruction: &Instruction) -> Option<CollectiveOperation<'_>> {
    let footprint = match instruction {
        Instruction::CooperativeMatmul { .. } => {
            return Some(crate::collective_mpp::operation(instruction));
        }
        Instruction::Prefill(a) => return Some(crate::prefill_check::operation(a)),
        Instruction::Layer(a) => return Some(crate::layer_check::operation(a)),
        Instruction::Attention(a) => return Some(crate::attention_check::operation(a)),
        Instruction::MatrixLoad {
            buffer,
            offset,
            stride,
            element,
            ..
        } => Some(Footprint {
            buffer,
            offset,
            rows: 8,
            columns: 8,
            stride: *stride,
            element: match element {
                MatrixElement::F16 => ScalarType::U16,
                MatrixElement::F32 => ScalarType::F32,
            },
            access: Access::Read,
            clipping: None,
        }),
        Instruction::MatrixStore {
            buffer,
            offset,
            stride,
            ..
        } => Some(Footprint {
            buffer,
            offset,
            rows: 8,
            columns: 8,
            stride: *stride,
            element: ScalarType::F32,
            access: Access::Write,
            clipping: None,
        }),
        Instruction::MatrixMultiplyAccumulate { .. } => None,
        Instruction::SimdSum { participants, .. } => {
            return Some(CollectiveOperation {
                participants: *participants,
                footprints: vec![],
            });
        }
        Instruction::Let { .. }
        | Instruction::Assign { .. }
        | Instruction::Store { .. }
        | Instruction::For { .. }
        | Instruction::If { .. }
        | Instruction::Barrier
        | Instruction::MatrixDeclare { .. } => return None,
    };
    Some(CollectiveOperation {
        participants: Participants::SimdGroup,
        footprints: footprint.into_iter().collect(),
    })
}
