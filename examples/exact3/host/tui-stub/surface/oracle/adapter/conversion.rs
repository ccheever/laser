use crate::tui_abi::ffi;

fn wire_action(
    plan: &Plan,
    ty: TypesId,
    depth: u32,
    reply: bool,
    tag: u32,
    bits: u64,
) -> Result<(u32, u32), String> {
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
    let action = ffi::tui_wire_action(reply, depth, kind, tag, elem, bits).unwrap();
    match action {
        10..=14 | 17 => Err(diagnostic(false, action, ty.0, 0, &[], "")),
        _ => Ok((action, kind)),
    }
}

#[derive(Default)]
struct Transfers {
    parts: Option<Pieces>,
    reply: Vec<u8>,
}
impl Transfers {
    // Drain every bounded K output before the next write. The final
    // Vec is private until the last VM request and root cleanup succeed.
    fn append(&mut self, session: &mut transport::host::Session, bytes: &[u8]) {
        for page in bytes.chunks(PAGE) {
            assert!(session.extend(0, page).unwrap());
            let start = self.reply.len();
            self.reply.resize(start + page.len(), 0);
            assert_eq!(
                session.finish(0, &mut self.reply[start..]).unwrap() as usize,
                page.len()
            );
        }
    }

    fn extent(
        &mut self,
        session: &mut transport::host::Session,
        action: u32,
        payload: u64,
        text: &str,
    ) {
        if action == 2 && text.len() > PAGE {
            let mut header = [0; 5];
            let n = ffi::tui_wire_string_header(text.len() as u64, &mut header).unwrap();
            assert_eq!(n, 5);
            self.append(session, &header);
            self.append(session, text.as_bytes());
        } else {
            let mut dst = vec![0; 9 + text.len()];
            let n = ffi::tui_wire_emit(action, payload, text.as_bytes(), &mut dst).unwrap();
            assert_ne!(n, u32::MAX);
            self.append(session, &dst[..n as usize]);
        }
    }
}

pub fn decode_call_args_to_js(
    vm: &mut Vm,
    plan: &Plan,
    types: &[TypesId],
    raw: &[u8],
) -> Result<Vec<JsValue>, String> {
    let mut session = wire_session();
    let mut io = Transfers {
        parts: read_arguments(&mut session, raw, types.len())?,
        reply: Vec::new(),
    };
    let saved = vm.roots.handles.len();
    let result = walk(
        vm,
        plan,
        types,
        Some(raw),
        JsValue::UNDEFINED,
        &mut session,
        &mut io,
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
    let mut session = wire_session();
    let mut io = Transfers::default();
    walk(vm, plan, &[ty], None, val, &mut session, &mut io)?;
    Ok(io.reply)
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

fn visit(
    vm: &mut Vm,
    plan: &Plan,
    args: Option<&[u8]>,
    val: &mut JsValue,
    session: &mut transport::host::Session,
    state: &[u64],
    io: &mut Transfers,
) -> Result<(u32, u64, u32, u32, u32), String> {
    let ty = TypesId(state[4] as u32);
    let i = state[3] as u32;
    let mut meta = [0; 3];
    let node = io.parts.as_mut().map(|p| p.take(state[1] as usize));
    let (tag, bits) = if let Some(index) = node {
        meta = io.parts.as_ref().unwrap().nodes[index].meta;
        (meta[0] as u32, meta[2])
    } else if args.is_some() {
        assert!(session.node(0, i, &mut meta, &mut []).unwrap());
        (meta[0] as u32, meta[2])
    } else {
        js_tag(*val)
    };
    let (action, kind) = wire_action(plan, ty, state[1] as u32, args.is_none(), tag, bits)?;
    let row = &plan.types[ty.0 as usize];
    let fields = row.fields.len;
    let mut count = meta[1] as u32;
    if let Some(raw) = args {
        *val = match action {
            0 => JsValue::from_f64(f64::from_bits(bits)),
            1 => JsValue::from_bool(bits != 0),
            2 => {
                let mut bytes;
                let bytes = if let Some(index) = node {
                    let end = io.parts.as_ref().unwrap().nodes[index].end;
                    &raw[end - count as usize..end]
                } else {
                    bytes = vec![0; count as usize];
                    assert!(session.node(0, i, &mut meta, &mut bytes).unwrap());
                    &bytes[..]
                };
                JsValue::from_string(
                    vm.alloc_str(std::str::from_utf8(&bytes).unwrap())
                        .map_err(|_| "OOM allocating string")?,
                )
            }
            3 | 4 => JsValue::NULL,
            5 => JsValue::UNDEFINED,
            6 => JsValue::from_object(
                alloc_array(vm, count as usize, ibex_heap::ElementsKind::PackedValues)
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
                return Err(match node {
                    Some(index) => io.parts.as_ref().unwrap().mismatch(raw, kind, index),
                    None => diagnostic(false, 15, kind, i, raw, ""),
                });
            }
            _ => unreachable!(),
        };
    } else {
        match action {
            0 | 1 | 3 | 4 | 5 => io.extent(session, action, bits, ""),
            2 => {
                let text = if val.is_string() {
                    unsafe { heap_string_to_rust(&vm.heap, val.as_ptr().unwrap()) }
                } else {
                    to_string_val(vm, *val)
                        .map_err(|_| diagnostic(false, 21, 0, 0, &[], &vm.format_value(*val)))?
                };
                let (op, text) = property(session, true, true, 0, &text);
                assert_eq!(op, 3);
                io.extent(session, 2, 0, &text);
            }
            6 => {
                // Ibex array lengths are stored in a u32.
                count = array_len(vm, val.as_ptr().unwrap()) as u32;
                io.extent(session, 6, count.into(), "");
            }
            7 => io.extent(session, 7, fields.into(), ""),
            16 | 18..=20 => {
                return Err(diagnostic(false, action, 0, 0, &[], &vm.format_value(*val)));
            }
            _ => unreachable!(),
        }
    }
    let token = if matches!(action, 6 | 7) {
        vm.push_root(*val) as u64
    } else {
        0
    };
    Ok((action, token, meta[2] as u32, count, fields))
}

fn walk(
    vm: &mut Vm,
    plan: &Plan,
    types: &[TypesId],
    args: Option<&[u8]>,
    mut val: JsValue,
    session: &mut transport::host::Session,
    io: &mut Transfers,
) -> Result<(), String> {
    let reply = args.is_none();
    let mut state = [0; 8];
    if reply {
        state[4] = types[0].0.into();
    }
    let (mut action, mut token, mut first, mut count, mut fields) = (0, 0, 0, 0, 0);
    let mut error = None;
    loop {
        let request = session
            .advance(
                0,
                &mut state,
                reply,
                types.len() as u32,
                error.is_some(),
                action,
                token,
                first,
                count,
                fields,
            )
            .unwrap();
        let root = state[5] as usize;
        let ordinal = state[6] as usize;
        let parent = || &plan.types[state[7] as usize];
        let field = || &plan.fields[parent().fields.start as usize + ordinal];
        match request {
            0 => return Ok(()),
            1 => token = types[state[2] as usize].0.into(),
            2 => match visit(vm, plan, args, &mut val, session, &state, io) {
                Ok(item) => (action, token, first, count, fields) = item,
                Err(e) => error = Some(e),
            },
            3 | 4 => {
                token = parent().elem.unwrap().0.into();
                if reply && request == 4 {
                    val = array_get(vm, vm.root_at(root).as_ptr().unwrap(), ordinal);
                }
            }
            5 => {
                token = field().ty.0.into();
                if reply {
                    let (op, name) = property(session, true, false, root, plan.str(field().name));
                    assert_eq!(op, 1);
                    let atom = vm.roots.atoms.intern(&name);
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
                let (op, name) = property(session, false, false, root, plan.str(field().name));
                assert_eq!(op, 2);
                let atom = vm.roots.atoms.intern(&name);
                let ptr = vm.root_at(root).as_ptr().unwrap();
                if put_own_prop_unchecked(vm, ptr, atom, val).is_err() {
                    error = Some(diagnostic(false, 22, 0, 0, &[], &name));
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
                        diagnostic(false, 23, ordinal as u32, 0, &[], &e)
                    } else {
                        diagnostic(false, 24, 0, 0, plan.str(field().name).as_bytes(), &e)
                    });
                }
            }
            12 => return Err(error.unwrap()),
            _ => panic!("invalid wire request {request}"),
        }
    }
}
