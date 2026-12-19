//! @ref LLP 0046.047.004#revision — the witness builder and the
//! traced interpreter must agree on every scalar operand of a call.
//! These are CheckIR slots. Nothing here changes physical layout.
use crate::{LocalId, PureExpr, RecordId, ScalarTy, Ty};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct RecordProjection {
    pub record: RecordId,
    pub first: usize,
    pub fields: Vec<ScalarTy>,
}

impl RecordProjection {
    /// The record and the field type must both match. A neighboring
    /// field of the same type is a distinct proof variable.
    pub fn slot(&self, record: RecordId, index: u32, ty: Ty) -> Option<usize> {
        let scalar = self.fields.get(index as usize)?;
        (record == self.record && ty == Ty::Scalar(*scalar)).then_some(self.first + index as usize)
    }

    pub fn accepts(&self, arg: &PureExpr) -> bool {
        match arg {
            PureExpr::Local(_, Ty::Record(id), _) => *id == self.record,
            // A field of a local has no nested evaluation sites. Pass
            // opaque coordinates. No proof identifies them with the root.
            PureExpr::FieldGet {
                base,
                ty: Ty::Record(id),
                ..
            } => *id == self.record && matches!(**base, PureExpr::Local(..)),
            PureExpr::RecordLit { record, fields, .. } => {
                *record == self.record
                    && fields.len() == self.fields.len()
                    && fields
                        .iter()
                        .zip(&self.fields)
                        .all(|(e, t)| e.ty() == Ty::Scalar(*t))
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProofTraceSchedule {
    pub tracked_locals: BTreeSet<LocalId>,
    pub tracked_lens: BTreeSet<LocalId>,
    pub records: BTreeMap<LocalId, RecordProjection>,
    pub record_result: Option<RecordId>,
    pub projected_calls: BTreeSet<u32>,
    /// The return operand supplies the slice length instead of an opaque read.
    pub length_calls: BTreeSet<u32>,
}
