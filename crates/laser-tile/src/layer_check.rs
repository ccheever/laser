//! Complete access/participant model of the fixed decode collectives.
use crate::Access;
use crate::collective::{CollectiveOperation, Footprint, Participants};
use crate::layer_ir::LayerInstruction as A;
use crate::lowered::{Expression, ScalarType};
fn f<'a>(
    buffer: &'a str,
    offset: &'a Expression,
    columns: usize,
    element: ScalarType,
    access: Access,
) -> Footprint<'a> {
    Footprint {
        buffer,
        offset,
        rows: 1,
        columns,
        stride: columns,
        element,
        access,
        clipping: None,
    }
}
pub(crate) fn operation(a: &A) -> CollectiveOperation<'_> {
    use Access::{Read, Write};
    use ScalarType::{F32, U8};
    let (participants, footprints) = match a {
        A::NormSquares {
            input,
            partial,
            zero,
            width,
            groups,
        } => (
            Participants::SimdGroupSet {
                first: 0,
                count: *groups,
            },
            vec![
                f(input, zero, *width, F32, Read),
                f(partial, zero, *groups, F32, Write),
            ],
        ),
        A::NormScale {
            input,
            gain,
            partial,
            output,
            zero,
            width,
            groups,
        } => (
            Participants::SimdGroupSet {
                first: 0,
                count: *groups,
            },
            vec![
                f(input, zero, *width, F32, Read),
                f(gain, zero, *width, F32, Read),
                f(partial, zero, *groups, F32, Read),
                f(output, zero, *width, F32, Write),
            ],
        ),
        A::Dot {
            weights,
            input,
            weight_offset,
            input_offset,
            k,
            ..
        } => (
            Participants::SimdGroup,
            vec![
                f(weights, weight_offset, k / 32 * 18, U8, Read),
                f(input, input_offset, *k, F32, Read),
            ],
        ),
    };
    CollectiveOperation {
        participants,
        footprints,
    }
}
