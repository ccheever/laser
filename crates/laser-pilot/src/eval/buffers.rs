use super::{EvalResult, Evaluator};
use crate::{
    builtins::arg,
    fault::Trap,
    place::{Place, Projection},
    value::*,
};

impl Evaluator<'_> {
    // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — the cursor lends a range while its position remains independently accessible
    pub(super) fn prepare_cursor_receiver(
        &mut self,
        mut arg: super::call::Argument,
        name: &str,
    ) -> Result<super::call::Argument, super::Flow> {
        if let Some(owner) = &arg.place {
            let mut pos = owner.clone();
            pos.path.push(Projection::Field("pos".into()));
            self.cx.world().read(&pos)?;
            if name == "cursor.take" {
                if owner.readonly {
                    return Err(
                        Trap::new("E_ACCESS_CONFLICT", "cursor receiver is read-only").into(),
                    );
                }
                let id = self
                    .cx
                    .world_mut()
                    .reserve_checked(&pos, crate::place::ReservationKind::Exclusive)?;
                arg.place.as_mut().unwrap().loans.push(id);
            }
        } else if name == "cursor.take" {
            return Err(Trap::type_error("inout cursor place").into());
        }
        Ok(arg)
    }

    pub(super) fn buffer_intrinsic(
        &mut self,
        name: &str,
        operand: usize,
        backing: Option<Place>,
    ) -> EvalResult {
        let Value::Tuple(mut args) = self.operand(operand).clone() else {
            unreachable!()
        };
        let first = arg(&args, 0)?.clone();
        match name {
            "bytes.view" | "string.view" | "list.view" => {
                let len = match &first {
                    Value::Str(s) => s.len(),
                    Value::List(xs) => xs.len(),
                    _ => first.as_bytes()?.len(),
                };
                let place = backing.unwrap_or_else(|| self.cx.world_mut().heap.cell(first));
                self.make_view(place, 0, len, false)
            }
            "slice.new" => {
                let Value::Bytes(backing) = first else {
                    return Err(Trap::type_error("bytes").into());
                };
                let start = arg(&args, 1)?.as_index()?;
                let len = arg(&args, 2)?.as_index()?;
                Ok(if start <= backing.len() && len <= backing.len() - start {
                    Value::some(Value::Slice {
                        backing,
                        start,
                        len,
                    })
                } else {
                    Value::none()
                })
            }
            "slice.view" | "slice.sub" | "slice.len" | "slice.start" | "slice.to_bytes" => {
                let Value::Slice {
                    backing,
                    start,
                    len,
                } = first
                else {
                    return Err(Trap::type_error("Slice").into());
                };
                Ok(match name {
                    "slice.len" => Value::size(len),
                    "slice.start" => Value::size(start),
                    "slice.sub" => {
                        let a = arg(&args, 1)?.as_index()?;
                        let n = arg(&args, 2)?.as_index()?;
                        if a <= len && n <= len - a {
                            Value::some(Value::Slice {
                                backing,
                                start: start + a,
                                len: n,
                            })
                        } else {
                            Value::none()
                        }
                    }
                    "slice.to_bytes" => Value::Bytes(backing[start..start + len].into()),
                    _ => {
                        let place = self.cx.world_mut().heap.cell(Value::Bytes(backing));
                        return self.make_view(place, start, len, false);
                    }
                })
            }
            "cursor.new" => {
                let Value::List(_) = first else {
                    return Err(Trap::type_error("List<u8>").into());
                };
                Ok(Value::Record {
                    def: CURSOR,
                    fields: vec![("buf".into(), first), ("pos".into(), Value::size(0))],
                })
            }
            "cursor.take" | "cursor.peek" | "cursor.remaining" | "cursor.position" => {
                let Value::Record {
                    def: CURSOR,
                    mut fields,
                } = first
                else {
                    return Err(Trap::type_error("Cursor").into());
                };
                let Value::List(buf) = &fields[0].1 else {
                    return Err(Trap::type_error("Cursor buffer").into());
                };
                let pos = fields[1].1.as_index()?;
                let remaining = buf
                    .len()
                    .checked_sub(pos)
                    .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "cursor position past end"))?;
                if name == "cursor.remaining" {
                    return Ok(Value::size(remaining));
                }
                if name == "cursor.position" {
                    return Ok(Value::size(pos));
                }
                let n = arg(&args, 1)?.as_index()?;
                if n > remaining {
                    return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "cursor past end").into());
                }
                let owner = backing.unwrap_or_else(|| {
                    self.cx.world_mut().heap.cell(Value::Record {
                        def: CURSOR,
                        fields: fields.clone(),
                    })
                });
                if name == "cursor.take" {
                    fields[1].1 = Value::size(pos + n);
                    let updated = Value::Record {
                        def: CURSOR,
                        fields,
                    };
                    let mut position = owner.clone();
                    position.path.push(Projection::Field("pos".into()));
                    self.cx
                        .world_mut()
                        .write(&position, Value::size(pos + n), false)?;
                    args[0] = updated;
                    self.task_mut().operands[operand] = Value::Tuple(args);
                }
                let mut place = owner;
                place.path.push(Projection::Field("buf".into()));
                place.range = Some(pos..pos + n);
                let mut view = self.make_view(place, pos, n, name == "cursor.take")?;
                if let Value::View { place, .. } = &mut view {
                    place.readonly = true;
                }
                Ok(view)
            }
            _ => Err(Trap::unsupported(name).into()),
        }
    }
}
