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

pub fn decode_call_args_to_js(
    vm: &mut Vm,
    plan: &Plan,
    types: &[TypesId],
    raw: &[u8],
) -> Result<Vec<JsValue>, String> {
    let args = Arguments::read(raw, types.len())?;
    let saved = vm.roots.handles.len();
    let result = walk(
        vm,
        plan,
        types,
        Some(&args),
        JsValue::UNDEFINED,
        &mut Vec::new(),
    )
    .map(|()| (0..types.len()).map(|i| vm.root_at(saved + i)).collect());
    vm.pop_roots(saved);
    result
}

pub fn encode_js_result_to_plan_bytes(
    vm: &mut Vm,
    plan: &Plan,
    val: JsValue,
    ty: TypesId,
) -> Result<Vec<u8>, String> {
    let mut dst = Vec::new();
    walk(vm, plan, &[ty], None, val, &mut dst)?;
    Ok(dst)
}

fn js_tag(val: JsValue) -> (u32, u64) {
    if let Some(n) = val.as_f64() {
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
    }
}

#[derive(Default)]
struct Completion {
    action: u32,
    token: u64,
    first: u32,
    count: u32,
    fields: u32,
}

fn visit(
    vm: &mut Vm,
    plan: &Plan,
    args: Option<&Arguments>,
    val: &mut JsValue,
    dst: &mut Vec<u8>,
    state: &[u64],
) -> Result<Completion, String> {
    let ty = TypesId(state[4] as u32);
    let i = state[3] as usize;
    let (tag, bits) = args.map_or_else(|| js_tag(*val), |a| (a.tag(i), a.data[i]));
    let action = wire_action(plan, ty, state[1] as usize, args.is_none(), tag, bits)?;
    let row = &plan.types[ty.0 as usize];
    let mut done = Completion {
        action,
        fields: row.fields.len,
        ..Default::default()
    };
    if let Some(a) = args {
        done.first = bits as u32;
        done.count = a.header[i] as u32;
        *val = match action {
            0 => JsValue::from_f64(f64::from_bits(bits)),
            1 => JsValue::from_bool(bits != 0),
            2 => JsValue::from_string(
                vm.alloc_str(a.string(i))
                    .map_err(|_| "OOM allocating string")?,
            ),
            3 | 4 => JsValue::NULL,
            5 => JsValue::UNDEFINED,
            6 => JsValue::from_object(
                alloc_array(
                    vm,
                    done.count as usize,
                    ibex_heap::ElementsKind::PackedValues,
                )
                .map_err(|_| "OOM allocating array")?,
            ),
            7 => JsValue::from_object(
                alloc_object_with_proto(
                    vm,
                    vm.roots.intrinsics.object_proto,
                    row.fields.len.max(1) as u16,
                )
                .map_err(|_| "OOM allocating object")?,
            ),
            15 => {
                return Err(format!(
                    "plan arg type mismatch: expected {:?}, got {:?}",
                    row.kind,
                    a.diagnostic(i)
                ));
            }
            _ => unreachable!(),
        };
    } else {
        match action {
            0 | 1 | 3 | 4 | 5 => extent(dst, action, bits, "")?,
            2 => {
                let text = if val.is_string() {
                    unsafe { heap_string_to_rust(&vm.heap, val.as_ptr().unwrap()) }
                } else {
                    to_string_val(vm, *val)
                        .map_err(|_| format!("expected string, got {}", vm.format_value(*val)))?
                };
                extent(dst, 2, 0, &text)?;
            }
            6 => {
                done.count = array_len(vm, val.as_ptr().unwrap())
                    .try_into()
                    .map_err(|_| "reply exceeds wire capacity")?;
                extent(dst, 6, done.count.into(), "")?;
            }
            7 => extent(dst, 7, done.fields.into(), "")?,
            16 => return Err(format!("expected number, got {}", vm.format_value(*val))),
            18 => return Err(format!("expected boolean, got {}", vm.format_value(*val))),
            19 => return Err(format!("expected array, got {}", vm.format_value(*val))),
            20 => return Err(format!("expected object, got {}", vm.format_value(*val))),
            _ => unreachable!(),
        }
    }
    if matches!(action, 6 | 7) {
        done.token = vm.push_root(*val) as u64;
    }
    Ok(done)
}

fn walk(
    vm: &mut Vm,
    plan: &Plan,
    types: &[TypesId],
    args: Option<&Arguments>,
    mut val: JsValue,
    dst: &mut Vec<u8>,
) -> Result<(), String> {
    let reply = args.is_none();
    let mut state = [0; 398];
    if reply {
        state[4] = types[0].0.into();
    }
    let mut done = Completion::default();
    let mut error = None;
    loop {
        let request = ffi::tui_wire_walk(
            &mut state,
            reply,
            types.len() as u32,
            error.is_some(),
            done.action,
            done.token,
            done.first,
            done.count,
            done.fields,
        )
        .unwrap();
        let root = state[5] as usize;
        let ordinal = state[6] as usize;
        let parent = || &plan.types[state[7] as usize];
        let field = || &plan.fields[parent().fields.start as usize + ordinal];
        match request {
            0 => return Ok(()),
            1 => done.token = types[state[2] as usize].0.into(),
            2 => match visit(vm, plan, args, &mut val, dst, &state) {
                Ok(item) => done = item,
                Err(e) => error = Some(e),
            },
            3 | 4 => {
                done.token = parent().elem.unwrap().0.into();
                if reply && request == 4 {
                    val = array_get(vm, vm.root_at(root).as_ptr().unwrap(), ordinal);
                }
            }
            5 => {
                done.token = field().ty.0.into();
                if reply {
                    let atom = vm.roots.atoms.intern(plan.str(field().name));
                    val = get_prop_by_atom(vm, vm.root_at(root), atom);
                }
            }
            6 => {
                let ptr = vm.root_at(root).as_ptr().unwrap();
                if array_push(vm, ptr, val).is_err() {
                    error = Some("OOM pushing array element".into());
                }
            }
            7 => {
                let name = plan.str(field().name);
                let atom = vm.roots.atoms.intern(name);
                let ptr = vm.root_at(root).as_ptr().unwrap();
                if put_own_prop_unchecked(vm, ptr, atom, val).is_err() {
                    error = Some(format!("OOM setting field `{name}`"));
                }
            }
            8 => {
                val = vm.root_at(root);
                vm.pop_roots(root);
            }
            9 => {
                vm.push_root(val);
            }
            10 | 11 => {
                vm.pop_roots(root);
                if reply {
                    let e = error.take().unwrap();
                    error = Some(if request == 10 {
                        format!("[{ordinal}]: {e}")
                    } else {
                        format!(".{}: {e}", plan.str(field().name))
                    });
                }
            }
            12 => return Err(error.unwrap()),
            _ => panic!("invalid wire request {request}"),
        }
    }
}
