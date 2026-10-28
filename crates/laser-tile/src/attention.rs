//! Named decode attention boundary. This primitive owns an entire query head;
//! its split records are internal to a checked two-dispatch host plan.
use crate::*;
use std::collections::BTreeMap;

pub use crate::attention_envelope::{AttentionEnvelope, compare, envelope};
pub use crate::attention_host::{check_plan, emit_plan, run_device, validate_bindings};
pub use crate::attention_lower::{AttentionPlan, lower};

pub const QUERY_HEADS: usize = 32;
pub const KV_HEADS: usize = 8;
pub const HEAD_DIM: usize = 64;
pub const RECORD_FLOATS: usize = 66;

pub(crate) fn dimensions(a: &DecodeAttention, parameters: &Parameters) -> Result<(usize, usize)> {
    let len = crate::validate::constant(&a.len, parameters)?;
    let splits = crate::validate::constant(&a.splits, parameters)?;
    if !(1..=4096).contains(&len) || !(1..=64).contains(&splits) {
        return Err(Diagnostic::new(
            "E_ATTENTION",
            "attend_decode supports context 1..=4096 and splits 1..=64",
        ));
    }
    Ok((len as usize, splits as usize))
}

pub(crate) fn validate_op(
    a: &DecodeAttention,
    kernel: &Kernel,
    parameters: &Parameters,
    buffers: &BTreeMap<String, TileType>,
    grid: [usize; 2],
) -> Result<TileType> {
    let (len, _) = dimensions(a, parameters)?;
    // @ref LLP 0010#574-if-the-tile-compiler-is-built — attention is a named
    // primitive, not permission to fuse arbitrary operations across split writers.
    let [
        Statement::Let {
            name,
            op: Op::AttendDecode(actual),
        },
        Statement::Store { value, .. },
    ] = kernel.body.as_slice()
    else {
        return Err(Diagnostic::new(
            "E_ATTENTION",
            "attend_decode must be the sole operation followed by its output store",
        ));
    };
    if actual != a || name != value || grid != [QUERY_HEADS, 1] || kernel.buffers.len() != 4 {
        return Err(Diagnostic::new(
            "E_ATTENTION",
            "attend_decode requires three read buffers, one output, and grid [32,1]",
        ));
    }
    for (name, element, shape) in [
        (&a.query, ElementType::F32, [QUERY_HEADS, HEAD_DIM]),
        (&a.kcache, ElementType::F16, [KV_HEADS * len, HEAD_DIM]),
        (&a.vcache, ElementType::F16, [KV_HEADS * len, HEAD_DIM]),
    ] {
        if !kernel
            .buffers
            .iter()
            .any(|b| b.name == *name && b.access == Access::Read)
            || buffers.get(name) != Some(&TileType { element, shape })
        {
            return Err(Diagnostic::new(
                "E_ATTENTION",
                format!("{name}: attend_decode requires readable {element}{shape:?}"),
            ));
        }
    }
    if a.query == a.kcache || a.query == a.vcache || a.kcache == a.vcache {
        return Err(Diagnostic::new(
            "E_ATTENTION",
            "query and KV bindings must be distinct",
        ));
    }
    let output = kernel
        .buffers
        .iter()
        .find(|b| b.access == Access::Write)
        .ok_or_else(|| Diagnostic::new("E_ATTENTION", "missing attention output"))?;
    if buffers[&output.name]
        != (TileType {
            element: ElementType::F32,
            shape: [QUERY_HEADS, HEAD_DIM],
        })
    {
        return Err(Diagnostic::new(
            "E_ATTENTION",
            "attention output must be f32[32,64]",
        ));
    }
    Ok(TileType {
        element: ElementType::F32,
        shape: [1, HEAD_DIM],
    })
}

pub fn operation(instance: &Instance) -> Result<&DecodeAttention> {
    match instance.kernel().body.first() {
        Some(Statement::Let {
            op: Op::AttendDecode(a),
            ..
        }) => Ok(a),
        _ => Err(Diagnostic::new(
            "E_ATTENTION",
            "expected an attend_decode instance",
        )),
    }
}

pub(crate) fn output_name(instance: &Instance) -> &str {
    &instance
        .kernel()
        .buffers
        .iter()
        .find(|b| b.access == Access::Write)
        .unwrap()
        .name
}
