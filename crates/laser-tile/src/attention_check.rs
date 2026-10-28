//! The complete memory/participant contract of each attention instruction.
//! Numerical correctness of these fixed instructions remains trusted.
use crate::attention_lower::{AttentionInstruction as A, MergeResult};
use crate::collective::{CollectiveOperation, Footprint, Participants};
use crate::lowered::{Expression, ScalarType};
use crate::{Access, Diagnostic, Result};

fn state(a: &A) -> Option<(&str, bool)> {
    match a {
        A::Init { state, .. } => Some((state, true)),
        A::Step { state, .. } | A::Publish { state, .. } => Some((state, false)),
        A::Merge { .. } => None,
    }
}

fn validate(a: &A) -> Result<()> {
    if let A::Step { steps, stride, .. } = a
        && (!(1..=4096).contains(steps)
            || !(64..=512).contains(stride)
            || !stride.is_multiple_of(64))
    {
        return Err(Diagnostic::new(
            "E_CHECK_COLLECTIVE",
            "attention step requires 1..=4096 ordered tokens and a 64..=512 stride divisible by 64",
        ));
    }
    if let A::Merge { count, groups, .. } = a
        && (!(1..=64).contains(count) || !(1..=8).contains(groups))
    {
        return Err(Diagnostic::new(
            "E_CHECK_COLLECTIVE",
            "attention merge requires 1..=64 records and 1..=8 complete SIMD groups",
        ));
    }
    Ok(())
}

pub(crate) fn declaration(a: &A, is_declared: impl Fn(&str) -> bool) -> Result<Option<&str>> {
    validate(a)?;
    match state(a) {
        Some((name, true)) => Ok(Some(name)),
        Some((name, false)) if !is_declared(name) => Err(Diagnostic::new(
            "E_CHECK_PATTERN",
            format!("undeclared attention carry '{name}'"),
        )),
        _ => Ok(None),
    }
}

fn footprint<'a>(
    buffer: &'a str,
    offset: &'a Expression,
    rows: usize,
    columns: usize,
    element: ScalarType,
    access: Access,
) -> Footprint<'a> {
    Footprint {
        buffer,
        offset,
        rows,
        columns,
        stride: columns,
        element,
        access,
        clipping: None,
    }
}

pub(crate) fn operation(a: &A) -> CollectiveOperation<'_> {
    let (participants, footprints) = match a {
        A::Init { query, offset, .. } => (
            Participants::SimdGroup,
            vec![footprint(
                query,
                offset,
                1,
                64,
                ScalarType::F32,
                Access::Read,
            )],
        ),
        A::Step {
            keys,
            values,
            offset,
            steps,
            stride,
            ..
        } => (
            Participants::SimdGroup,
            [keys, values]
                .into_iter()
                .map(|buffer| Footprint {
                    buffer,
                    offset,
                    rows: *steps,
                    columns: 64,
                    stride: *stride,
                    element: ScalarType::U16,
                    access: Access::Read,
                    clipping: None,
                })
                .collect(),
        ),
        A::Publish {
            records, offset, ..
        } => (
            Participants::SimdGroup,
            vec![footprint(
                records,
                offset,
                1,
                66,
                ScalarType::F32,
                Access::Write,
            )],
        ),
        A::Merge {
            records,
            offset,
            count,
            output,
            output_offset,
            groups,
            result,
        } => (
            Participants::SimdGroupSet {
                first: 0,
                count: *groups,
            },
            vec![
                footprint(records, offset, *count, 66, ScalarType::F32, Access::Read),
                footprint(
                    output,
                    output_offset,
                    1,
                    if *result == MergeResult::Record {
                        66
                    } else {
                        64
                    },
                    ScalarType::F32,
                    Access::Write,
                ),
            ],
        ),
    };
    CollectiveOperation {
        participants,
        footprints,
    }
}
