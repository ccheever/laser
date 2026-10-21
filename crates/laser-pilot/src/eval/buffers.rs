use super::{EvalResult, Evaluator};
use crate::{builtins::arg, fault::Trap, place::Projection, value::*};

impl Evaluator<'_> {
    pub(super) fn buffer_intrinsic(&mut self, name: &str, operand: usize) -> EvalResult {
        let Value::Tuple(mut args) = self.operand(operand).clone() else {
            unreachable!()
        };
        let first = arg(&args, 0)?.clone();
        match name {
            "bytes.view" => {
                let len = first.as_bytes()?.len();
                let place = self
                    .task()
                    .place_operands
                    .last()
                    .cloned()
                    .unwrap_or_else(|| self.cx.world_mut().heap.cell(first));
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
                if name == "cursor.remaining" {
                    return Ok(Value::size(buf.len() - pos));
                }
                if name == "cursor.position" {
                    return Ok(Value::size(pos));
                }
                let n = arg(&args, 1)?.as_index()?;
                if n > buf.len() - pos {
                    return Err(Trap::new("E_INDEX_OUT_OF_RANGE", "cursor past end").into());
                }
                let owner = self
                    .task()
                    .place_operands
                    .last()
                    .cloned()
                    .unwrap_or_else(|| {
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
                    self.cx.world_mut().write(&owner, updated.clone(), false)?;
                    args[0] = updated;
                    self.task_mut().operands[operand] = Value::Tuple(args);
                }
                let mut place = owner;
                place.path.push(Projection::Field("buf".into()));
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
