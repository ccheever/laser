//! @ref LLP 0041#pilot-test-costs — a read-only argument carries a
//! range in one buffer. A write detaches the affected region first.
//! Mutable aliases still use the interpreter's explicit writeback map.
use std::{ops::Range, sync::Arc};

#[cfg(test)]
pub(crate) mod bindings;

use super::{PilotTrap, Val};
use laser_ir::{PureExpr, Ty};
use laser_syntax::ParamMode;

#[derive(Clone, Debug, PartialEq)]
enum Buffer {
    Bytes(Vec<u8>),
    Values(Vec<Val>),
}

/// An internal read-only slice. The caller-facing API continues to
/// consume and return owned Val::Bytes and Val::Slice values.
#[derive(Clone, Debug, PartialEq)]
pub struct SliceView {
    buffer: Arc<Buffer>,
    range: Range<usize>,
    // @ref LLP 0043.025.003#across-a-call — tags in a shared backing
    // always refer to its first module, even after another forwarding hop.
    pub(super) row_origin: Option<(usize, laser_ir::RecordId)>,
}

impl SliceView {
    pub(super) fn len(&self) -> usize {
        self.range.len()
    }
}

pub(super) enum SliceRef<'a> {
    Bytes(&'a [u8]),
    Values(&'a [Val]),
}

impl SliceRef<'_> {
    pub fn len(&self) -> usize {
        match self {
            Self::Bytes(b) => b.len(),
            Self::Values(v) => v.len(),
        }
    }
}

impl Val {
    // @ref LLP 0041.007#trial-revision — convert the interpreter's
    // boxed scalar representation only at the arena boundary.
    pub(super) fn arena_bytes(&self) -> Result<Vec<u8>, PilotTrap> {
        let Self::Arena { items, .. } = self else {
            return Err(PilotTrap::Unsupported("expected a byte arena".into()));
        };
        items
            .iter()
            .map(|item| {
                if let Val::Int(n) = item {
                    if let Ok(b) = u8::try_from(*n) {
                        return Ok(b);
                    }
                }
                Err(PilotTrap::Unsupported("invalid byte in arena".into()))
            })
            .collect()
    }

    pub(super) fn slice(&self) -> Option<SliceRef<'_>> {
        Some(match self {
            Self::Bytes(b) => SliceRef::Bytes(b),
            Self::Slice(v) => SliceRef::Values(v),
            Self::View(SliceView { buffer, range, .. }) => match &**buffer {
                Buffer::Bytes(b) => SliceRef::Bytes(&b[range.clone()]),
                Buffer::Values(v) => SliceRef::Values(&v[range.clone()]),
            },
            _ => return None,
        })
    }

    pub(super) fn bytes(&self) -> Option<&[u8]> {
        match self.slice()? {
            SliceRef::Bytes(b) => Some(b),
            SliceRef::Values(_) => None,
        }
    }

    pub(super) fn share(&mut self) {
        let (buffer, len) = match self {
            Self::Bytes(b) => {
                let len = b.len();
                (Buffer::Bytes(std::mem::take(b)), len)
            }
            Self::Slice(v) => {
                let len = v.len();
                (Buffer::Values(std::mem::take(v)), len)
            }
            _ => return,
        };
        *self = Self::View(SliceView {
            buffer: Arc::new(buffer),
            range: 0..len,
            row_origin: None,
        });
    }

    // @ref LLP 0043.025.003#across-a-call — share_inputs has already
    // moved the local buffer into an Arc. Keep its original tags on every hop.
    pub(super) fn forward_rows(
        &mut self,
        source: laser_ir::RecordId,
        home: impl FnOnce() -> Option<usize>,
    ) -> Result<(), PilotTrap> {
        let Self::View(view) = self else {
            return Err(PilotTrap::Unsupported("expected borrowed rows".into()));
        };
        if !matches!(&*view.buffer, Buffer::Values(_)) {
            return Err(PilotTrap::Unsupported("expected row values".into()));
        }
        if view.row_origin.is_none() {
            let index =
                home().ok_or_else(|| PilotTrap::Unsupported("missing row origin".into()))?;
            view.row_origin = Some((index, source));
        }
        Ok(())
    }

    pub(super) fn window(&mut self, at: i128, tail: bool) -> Result<Val, PilotTrap> {
        self.share();
        let Self::View(v) = self else {
            return Err(PilotTrap::Unsupported(format!("slice window on {self:?}")));
        };
        let len = v.range.len();
        if at < 0 || at > len as i128 {
            let op = if tail { "tail" } else { "take" };
            return Err(PilotTrap::Bounds {
                detail: format!("slice.{op}({at}) out of bounds (len={len})"),
            });
        }
        let cut = v.range.start + at as usize;
        let range = if tail {
            cut..v.range.end
        } else {
            v.range.start..cut
        };
        Ok(Self::View(SliceView {
            buffer: v.buffer.clone(),
            range,
            row_origin: v.row_origin,
        }))
    }

    pub(super) fn make_owned(&mut self) {
        if !matches!(self, Self::View(_)) {
            return;
        }
        let Self::View(SliceView { buffer, range, .. }) = std::mem::replace(self, Self::Unit)
        else {
            unreachable!()
        };
        *self = match Arc::try_unwrap(buffer) {
            Ok(Buffer::Bytes(b)) if range.len() == b.len() => Self::Bytes(b),
            Ok(Buffer::Values(v)) if range.len() == v.len() => Self::Slice(v),
            Ok(b) => b.copy_window(range),
            Err(b) => b.copy_window(range),
        }
    }
}

impl Buffer {
    fn copy_window(&self, range: Range<usize>) -> Val {
        match self {
            Self::Bytes(b) => Val::Bytes(b[range].to_vec()),
            Self::Values(v) => Val::Slice(v[range].to_vec()),
        }
    }
}

pub(super) fn share_inputs(args: &[(ParamMode, PureExpr)], env: &mut [Val]) {
    for (mode, arg) in args {
        if let (ParamMode::In, PureExpr::Local(id, Ty::Slice { .. } | Ty::SlabView(_), _)) =
            (mode, arg)
        {
            env[id.0 as usize].share();
        }
    }
}

pub(super) fn project(value: &mut Val, field: Option<u32>) -> Result<&mut Val, PilotTrap> {
    let Some(i) = field else { return Ok(value) };
    if let Val::Record(_, fields) = value {
        if let Some(child) = fields.get_mut(i as usize) {
            return Ok(child);
        }
    }
    Err(PilotTrap::Unsupported(
        "invalid record field for a slice".into(),
    ))
}

// A direct store changes one element. A returning edit call can change
// any element of its view. Propagate that range, including nested offsets,
// without allocating or copying the other elements at each level.
pub(super) fn writeback(
    mut child: laser_ir::LocalId,
    f: &laser_ir::IrFunction,
    env: &mut [Val],
    aliases: &super::ViewAliasMap,
    changed: Option<usize>,
) -> Result<(), PilotTrap> {
    let mut start = changed.unwrap_or(0);
    let mut count = changed.map(|_| 1);
    let mut remaining = aliases.len();
    while let Some(&super::ViewParent {
        parent,
        field,
        offset,
        len,
    }) = aliases.get(&child)
    {
        let n = *count.get_or_insert(len);
        if (field.is_some() && aliases.contains_key(&parent))
            || remaining == 0
            || start > len
            || n > len - start
            || offset.checked_add(len).is_none()
        {
            return Err(PilotTrap::Unsupported(
                "inconsistent mutable view path".into(),
            ));
        }
        remaining -= 1;
        let (p, c) = (parent.0 as usize, child.0 as usize);
        let Ok([dst, src]) = env.get_disjoint_mut([p, c]) else {
            return Err(PilotTrap::Unsupported("invalid slice parent".into()));
        };
        // @ref LLP 0043.025.011#after-review — this descriptor dies
        // with the call. Publish its complete owned buffer once, without
        // detaching a stale snapshot and cloning every record into it.
        if let Ty::FixedRows { row, len: capacity } = f.locals[p].ty {
            if !f.locals[c].is_temp
                || f.locals[c].ty != Ty::RowEdit(row)
                || changed.is_some()
                || field.is_some()
                || offset != 0
                || aliases.contains_key(&parent)
                || len != capacity as usize
                || dst.slice().is_none_or(|v| v.len() != len)
                || !matches!(src, Val::Slice(rows) if rows.len() == len)
            {
                return Err(PilotTrap::Unsupported("inconsistent fixed row edit".into()));
            }
            *dst = std::mem::replace(src, Val::Unit);
            return Ok(());
        }
        let dst = project(dst, field)?;
        if field.is_some() && (offset != 0 || dst.slice().is_none_or(|v| v.len() != len)) {
            return Err(PilotTrap::Unsupported("invalid direct field extent".into()));
        }
        dst.make_owned();
        let at = offset + start;
        match (dst, src.slice()) {
            (Val::Arena { items, .. }, Some(SliceRef::Bytes(cb)))
                if offset == 0 && items.len() == len && cb.len() == len =>
            {
                for (item, &b) in items[start..start + n]
                    .iter_mut()
                    .zip(&cb[start..start + n])
                {
                    *item = Val::Int(i128::from(b));
                }
            }
            (Val::Bytes(pb), Some(SliceRef::Bytes(cb)))
                if offset + len <= pb.len() && cb.len() == len =>
            {
                pb[at..at + n].copy_from_slice(&cb[start..start + n])
            }
            (Val::Slice(pv), Some(SliceRef::Values(cv)))
                if offset + len <= pv.len() && cv.len() == len =>
            {
                pv[at..at + n].clone_from_slice(&cv[start..start + n])
            }
            _ => {
                return Err(PilotTrap::Unsupported(
                    "inconsistent mutable view extent".into(),
                ));
            }
        }
        start = at;
        child = parent;
    }
    // A mutable local slice is always derived. A parameter, array,
    // record or arena legitimately ends the path at this call frame.
    let root = f
        .locals
        .get(child.0 as usize)
        .ok_or_else(|| PilotTrap::Unsupported("missing view root".into()))?;
    if matches!(root.ty, Ty::Slice { writable: true, .. }) && !root.is_param {
        return Err(PilotTrap::Unsupported("missing mutable view parent".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExecOutcome, PilotState};

    #[test]
    fn forwarding_rows_keeps_the_original_allocation_and_tags() {
        use laser_ir::{LocalId, RecordId};
        let row = RecordId(4);
        let arg = PureExpr::Local(LocalId(0), Ty::SlabView(row), Default::default());
        for n in [1, 4096] {
            let data = vec![Val::Record(row, vec![Val::Int(3)]); n];
            let address = data.as_ptr();
            let mut env = [Val::Slice(data)];
            share_inputs(&[(ParamMode::In, arg.clone())], &mut env);
            let mut call = env[0].clone();
            call.forward_rows(row, || Some(7)).unwrap();
            let mut next = call.clone();
            next.forward_rows(RecordId(0), || panic!("lost home"))
                .unwrap();
            let Some(SliceRef::Values(items)) = next.slice() else {
                panic!()
            };
            assert_eq!(items.as_ptr(), address);
            let Val::View(view) = next else { panic!() };
            assert_eq!(view.row_origin, Some((7, row)));
            assert_eq!(Arc::strong_count(&view.buffer), 3);
        }
    }

    #[test]
    fn windows_share_their_backing_and_detach_on_write() {
        let mut b = Val::Bytes(vec![1, 2, 3, 4]);
        let origin = b.bytes().unwrap().as_ptr();
        let mut tail = b.window(1, true).unwrap();
        let prefix = tail.window(2, false).unwrap();
        assert_eq!(prefix.bytes(), Some(&[2, 3][..]));
        assert_eq!(prefix.bytes().unwrap().as_ptr(), origin.wrapping_add(1));
        assert_eq!(tail.window(3, true).unwrap().bytes(), Some(&[][..]));
        assert!(matches!(
            tail.window(-1, false),
            Err(PilotTrap::Bounds { .. })
        ));
        assert!(matches!(
            tail.window(i128::MAX, true),
            Err(PilotTrap::Bounds { .. })
        ));
        b.make_owned();
        if let Val::Bytes(v) = &mut b {
            v[1] = 12;
        } else {
            panic!("expected owned bytes");
        }
        assert_eq!(prefix.bytes().unwrap(), [2, 3]);
        let mut a = Val::Slice(vec![Val::Int(7); 2048]);
        a.share();
        let mut a2 = a.clone();
        let copy = a2.window(7, false).unwrap();
        let (Some(SliceRef::Values(a)), Some(SliceRef::Values(copy))) = (a.slice(), copy.slice())
        else {
            panic!("expected values");
        };
        assert_eq!(a.as_ptr(), copy.as_ptr());
    }

    #[test]
    fn postcondition_refusal_keeps_caller_values_and_nested_edits_write_only_their_range() {
        let m = laser_ir::elaborate_source(
            "writeback",
            r#"
fn place(inout dst: Slice[u8]) -> u32 {
  dst.set(1,7)
  return 2
}
fn good(inout dst: Slice[u8]) -> u32 {
  let x=place(inout dst: dst.tail_mut(1).take_mut(2))
  return x
}
fn bad(inout dst: Slice[u8]) -> u32
  ensures: result == 0
{
  return good(inout dst: dst)
}
"#,
        );
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let mut args = [Val::Bytes(vec![1, 2, 3, 4])];
        let mut pilot = PilotState::new(&m, 50);
        let (out, _) = pilot.eval_fn_with_trace("bad", &mut args);
        assert!(
            matches!(
                out,
                ExecOutcome::Trap(PilotTrap::ContractViolation {
                    kind: "ensures",
                    ..
                })
            ),
            "{out:?}"
        );
        assert_eq!(args[0], Val::Bytes(vec![1, 2, 3, 4]));
        let (out, _) = pilot.eval_fn_with_trace("good", &mut args);
        assert_eq!(out, ExecOutcome::Return(Val::Int(2)));
        assert_eq!(args[0], Val::Bytes(vec![1, 2, 7, 4]));
    }
}

#[cfg(test)]
#[test]
fn incomplete_parent_chain_is_an_error() {
    use super::{ViewAliasMap, ViewParent};
    use laser_ir::LocalId;
    let m = laser_ir::elaborate_source(
        "back",
        "fn write(inout s: Slice[u8]) -> u32 { let v=s.tail_mut(1)\n return v.len }",
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let f = &m.functions[0];
    let mut env = vec![Val::Bytes(vec![0; 2]); f.locals.len()];
    let child = f.locals.last().unwrap().id;
    let middle = LocalId(1);
    assert_ne!(child, middle);
    let root = f.params[0];
    let mut links = ViewAliasMap::new();
    env[child.0 as usize] = Val::Bytes(vec![8, 9]);
    env[middle.0 as usize] = Val::Bytes(vec![3, 4, 5]);
    env[root.0 as usize] = Val::Bytes(vec![11, 12, 13, 14, 15]);
    links.insert(
        child,
        ViewParent {
            parent: middle,
            offset: 1,
            len: 2,
            field: None,
        },
    );
    assert!(writeback(child, f, &mut env, &links, Some(1)).is_err());
    links.insert(
        middle,
        ViewParent {
            parent: root,
            offset: 1,
            len: 2,
            field: None,
        },
    );
    assert!(writeback(child, f, &mut env, &links, Some(1)).is_err());
    links.get_mut(&middle).unwrap().len = 3;
    writeback(child, f, &mut env, &links, Some(1)).unwrap();
    assert_eq!(env[root.0 as usize], Val::Bytes(vec![11, 12, 13, 9, 15]));
    env[root.0 as usize] = Val::Record(laser_ir::RecordId(0), vec![Val::Bytes(vec![0; 4])]);
    links.get_mut(&middle).unwrap().field = Some(0);
    assert!(writeback(child, f, &mut env, &links, None).is_err());
    links.get_mut(&middle).unwrap().offset = 0;
    assert!(writeback(child, f, &mut env, &links, None).is_err());
}
