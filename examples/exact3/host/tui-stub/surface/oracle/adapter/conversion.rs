use crate::tui_abi::ffi;

fn wire_action(
    plan: &Plan,
    ty: TypesId,
    depth: usize,
    reply: bool,
    tag: u32,
    bits: u64,
) -> Result<u32, String> {
    let row = plan.types.get(ty.0 as usize);
    let kind = match row.map(|r| r.kind) {
        Some(TypeKind::Number) => 0,
        Some(TypeKind::Bool) => 1,
        Some(TypeKind::String) => 2,
        Some(TypeKind::Unit) => 3,
        Some(TypeKind::Option) => 4,
        Some(TypeKind::List) => 5,
        Some(TypeKind::Record) => 6,
        None => 7,
    };
    let elem = row.is_some_and(|r| r.elem.is_some());
    match ffi::tui_wire_action(reply, depth.try_into().unwrap(), kind, tag, elem, bits).unwrap() {
        10 => Err("argument nesting depth exceeded".into()),
        11 => Err("reply nesting depth exceeded".into()),
        12 => Err(format!("unknown type id {}", ty.0)),
        13 => Err("option type missing elem".into()),
        14 => Err("list type missing elem".into()),
        17 => Err("non-finite number in reply".into()),
        action => Ok(action),
    }
}

fn extent(dst: &mut Vec<u8>, action: u32, payload: u64, text: &str) -> Result<(), String> {
    let begin = dst.len();
    dst.resize(begin + 9 + text.len(), 0);
    let n = ffi::tui_wire_emit(action, payload, text.as_bytes(), &mut dst[begin..]).unwrap();
    if n == u32::MAX {
        return Err("reply exceeds wire capacity".into());
    }
    dst.truncate(begin + n as usize);
    Ok(())
}

pub fn encode_js_result_to_plan_bytes(
    vm: &mut Vm,
    plan: &Plan,
    val: JsValue,
    ty: TypesId,
) -> Result<Vec<u8>, String> {
    let mut dst = Vec::new();
    emit_js(vm, plan, val, ty, 0, &mut dst)?;
    Ok(dst)
}

fn emit_js(
    vm: &mut Vm,
    plan: &Plan,
    val: JsValue,
    ty: TypesId,
    depth: usize,
    dst: &mut Vec<u8>,
) -> Result<(), String> {
    let (tag, bits) = if let Some(n) = val.as_f64() {
        (0, n.to_bits())
    } else if let Some(b) = val.as_bool() {
        (1, u64::from(b))
    } else if val.is_string() {
        (2, 0)
    } else if val.is_null() {
        (3, 0)
    } else if val.is_undefined() {
        (4, 0)
    } else if val.is_object() {
        (6, 0)
    } else {
        (8, 0)
    };
    let action = wire_action(plan, ty, depth, true, tag, bits)?;
    let row = &plan.types[ty.0 as usize];
    match action {
        0 | 1 | 3 | 4 => extent(dst, action, bits, ""),
        2 => {
            let text = if val.is_string() {
                unsafe { heap_string_to_rust(&vm.heap, val.as_ptr().unwrap()) }
            } else {
                to_string_val(vm, val)
                    .map_err(|_| format!("expected string, got {}", vm.format_value(val)))?
            };
            extent(dst, action, 0, &text)
        }
        5 => {
            extent(dst, action, 0, "")?;
            emit_js(vm, plan, val, row.elem.unwrap(), depth + 1, dst)
        }
        6 | 7 => {
            let root = vm.push_root(val);
            let result = (|| {
                if action == 6 {
                    let len = array_len(vm, vm.root_at(root).as_ptr().unwrap());
                    extent(dst, action, len as u64, "")?;
                    for i in 0..len {
                        let ptr = vm.root_at(root).as_ptr().unwrap();
                        let v = array_get(vm, ptr, i);
                        emit_js(vm, plan, v, row.elem.unwrap(), depth + 1, dst)
                            .map_err(|e| format!("[{i}]: {e}"))?;
                    }
                } else {
                    extent(dst, action, row.fields.len.into(), "")?;
                    let start = row.fields.start as usize;
                    for f in &plan.fields[start..start + row.fields.len as usize] {
                        let name = plan.str(f.name);
                        let atom = vm.roots.atoms.intern(name);
                        let obj = vm.root_at(root);
                        let v = get_prop_by_atom(vm, obj, atom);
                        emit_js(vm, plan, v, f.ty, depth + 1, dst)
                            .map_err(|e| format!(".{name}: {e}"))?;
                    }
                }
                Ok(())
            })();
            vm.pop_roots(root);
            result
        }
        16 => Err(format!("expected number, got {}", vm.format_value(val))),
        18 => Err(format!("expected boolean, got {}", vm.format_value(val))),
        19 => Err(format!("expected array, got {}", vm.format_value(val))),
        20 => Err(format!("expected object, got {}", vm.format_value(val))),
        _ => unreachable!(),
    }
}
