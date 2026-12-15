//! @ref LLP 0041#pilot-test-costs — a read-only argument carries a
//! range in one buffer. A write detaches the affected region first.
//! Mutable aliases still use the interpreter's explicit writeback map.
use std::{ops::Range, sync::Arc};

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
            Self::View(SliceView { buffer, range }) => match &**buffer {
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
        });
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
        }))
    }

    pub(super) fn make_owned(&mut self) {
        if !matches!(self, Self::View(_)) {
            return;
        }
        let Self::View(SliceView { buffer, range }) = std::mem::replace(self, Self::Unit) else {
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

// A direct store changes one element. A returning edit call can change
// any element of its view. Propagate that range, including nested offsets,
// without allocating or copying the other elements at each level.
pub(super) fn writeback(
    mut child: laser_ir::LocalId,
    env: &mut [Val],
    aliases: &super::ViewAliasMap,
    changed: Option<usize>,
) {
    let mut start = changed.unwrap_or(0);
    let mut count = changed.map(|_| 1);
    while let Some(&(parent, offset, len)) = aliases.get(&child) {
        let n = *count.get_or_insert(len);
        let (p, c) = (parent.0 as usize, child.0 as usize);
        let Ok([dst, src]) = env.get_disjoint_mut([p, c]) else {
            break;
        };
        dst.make_owned();
        let at = offset + start;
        match (dst, src.slice()) {
            (Val::Arena { items, .. }, Some(SliceRef::Bytes(cb)))
                if offset == 0 && items.len() == len && cb.len() == len && start + n <= len =>
            {
                for (item, &b) in items[start..start + n]
                    .iter_mut()
                    .zip(&cb[start..start + n])
                {
                    *item = Val::Int(i128::from(b));
                }
            }
            (Val::Bytes(pb), Some(SliceRef::Bytes(cb)))
                if offset + len <= pb.len() && cb.len() == len && start + n <= len =>
            {
                pb[at..at + n].copy_from_slice(&cb[start..start + n])
            }
            (Val::Slice(pv), Some(SliceRef::Values(cv)))
                if offset + len <= pv.len() && cv.len() == len && start + n <= len =>
            {
                pv[at..at + n].clone_from_slice(&cv[start..start + n])
            }
            _ => break,
        }
        start = at;
        child = parent;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExecOutcome, PilotState};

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
