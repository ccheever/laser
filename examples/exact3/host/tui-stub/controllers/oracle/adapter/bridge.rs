use crate::tui_abi::ffi;

fn note(code: u32, x: u64, y: u64, detail: &str, inner: &str) -> String {
    let mut dst = vec![0; (detail.len() + inner.len() + 128).min(u32::MAX as usize)];
    let n = ffi::tui_wire_note(code, x, y, detail.as_bytes(), inner.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn problem(code: u32) -> String {
    note(code, 0, 0, "", "")
}

struct Arguments {
    header: Vec<u64>,
    data: Vec<u64>,
    text: Vec<u8>,
}
impl Arguments {
    fn read(raw: &[u8], arity: u32) -> Result<Self, String> {
        let mut out = Self {
            header: vec![],
            data: vec![],
            text: vec![],
        };
        let mut progress = [0; 4];
        loop {
            let tag = ffi::tui_args(
                raw,
                arity,
                &mut progress,
                &mut out.header,
                &mut out.data,
                &mut out.text,
            )
            .unwrap();
            let [_, x, y, n] = progress;
            match tag {
                0 => return Ok(out),
                0xfffffffe => return Err(note(120, arity as u64, n, "", "")),
                0xfffffffd => {
                    assert!(x as usize > out.header.len() || y as usize > out.text.len());
                    out.header.resize(x as usize, 0);
                    out.data.resize(x as usize, 0);
                    out.text.resize(y as usize, 0);
                }
                1 | 10 | 11 | 16..=18 => return Err(note(tag + 100, x, y, "", "")),
                _ => return Err("argument storage exhausted".into()),
            }
        }
    }

    fn describe(&self, i: u32) -> String {
        let mut dst = vec![0; 128];
        loop {
            let n = ffi::tui_wire_debug(i, &self.header, &self.data, &self.text, &mut dst).unwrap();
            if n != u32::MAX {
                dst.truncate(n as usize);
                return String::from_utf8(dst).unwrap();
            }
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
        }
    }
}

fn classify(v: JsValue) -> (u32, u64) {
    if let Some(n) = v.as_f64() {
        (0, n.to_bits())
    } else if let Some(b) = v.as_bool() {
        (1, u64::from(b))
    } else if v.is_string() {
        (2, 0)
    } else if v.is_null() {
        (3, 0)
    } else if v.is_undefined() {
        (4, 0)
    } else if v.is_object() {
        (6, 0)
    } else {
        (8, 0)
    }
}

fn extent(dst: &mut Vec<u8>, action: u32, payload: u64, text: &str) -> Result<JsValue, String> {
    let begin = dst.len();
    dst.resize(begin + (9 + text.len()).min(u32::MAX as usize), 0);
    let len = ffi::tui_wire_emit(action, payload, text.as_bytes(), &mut dst[begin..]).unwrap();
    if len == u32::MAX {
        return Err("reply exceeds wire capacity".into());
    }
    dst.truncate(begin + len as usize);
    Ok(JsValue::UNDEFINED)
}

// Each Rust call frame holds VM resources for one K traversal row.
// K issues the descent requests, field selection, unwind and release.
struct Traversal<'a> {
    plan: &'a Plan,
    input: Option<&'a Arguments>,
    output: Vec<u8>,
}
impl Traversal<'_> {
    fn run(
        &mut self,
        vm: &mut Vm,
        ty: TypesId,
        depth: u32,
        node: u32,
        val: JsValue,
    ) -> Result<JsValue, String> {
        let reply = self.input.is_none();
        let row = self.plan.types.get(ty.0 as usize);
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
        let elem = row.and_then(|r| r.elem);
        let (first, fields) = row.map_or((0, 0), |r| (r.fields.start, r.fields.len));
        let (tag, bits, mut count) = match self.input {
            Some(a) => {
                let h = a.header[node as usize];
                ((h >> 32) as u32, a.data[node as usize], h as u32)
            }
            None => {
                let (t, b) = classify(val);
                (t, b, 0)
            }
        };
        let action = ffi::tui_wire_action(reply, depth, kind, tag, elem.is_some(), bits).unwrap();
        let (mut step, mut root) = (0, 0);
        let mut f = [0; 6];
        let mut result = Ok(JsValue::UNDEFINED);
        loop {
            step = ffi::tui_wire_walk(
                reply,
                action,
                step,
                result.is_ok(),
                depth,
                bits as u32,
                count,
                first,
                fields,
                &mut f,
            )
            .unwrap();
            let [idx, len, base, schema, child_depth, capacity] = f;
            let field = || &self.plan.fields[(schema + idx) as usize];
            match step {
                0 => return result,
                1 | 3 if reply => result = extent(&mut self.output, action, bits, ""),
                1 => {
                    result = Ok(match action {
                        0 => JsValue::from_f64(f64::from_bits(bits)),
                        1 => JsValue::from_bool(bits != 0),
                        3 | 4 => JsValue::NULL,
                        _ => unreachable!(),
                    })
                }
                2 if reply => {
                    let s = if tag == 2 {
                        unsafe { heap_string_to_rust(&vm.heap, val.as_ptr().unwrap()) }
                    } else {
                        to_string_val(vm, val)
                            .map_err(|_| note(21, 0, 0, &vm.format_value(val), ""))?
                    };
                    result = extent(&mut self.output, 2, 0, &s);
                }
                2 => {
                    let start = bits as usize;
                    let raw = &self.input.unwrap().text[start..start + count as usize];
                    result = vm
                        .alloc_str(std::str::from_utf8(raw).unwrap())
                        .map(JsValue::from_string)
                        .map_err(|_| problem(22));
                }
                4 => result = self.run(vm, elem.unwrap(), child_depth, base, val),
                5 => match alloc_array(vm, len as usize, ibex_heap::ElementsKind::PackedValues) {
                    Ok(p) => root = vm.push_root(JsValue::from_object(p)),
                    Err(_) => result = Err(problem(23)),
                },
                6 => match alloc_object_with_proto(
                    vm,
                    vm.roots.intrinsics.object_proto,
                    capacity as u16,
                ) {
                    Ok(p) => root = vm.push_root(JsValue::from_object(p)),
                    Err(_) => result = Err(problem(24)),
                },
                7 => root = vm.push_root(val),
                8 => {
                    count = array_len(vm, vm.root_at(root).as_ptr().unwrap())
                        .try_into()
                        .unwrap()
                }
                9 => result = extent(&mut self.output, action, len as u64, ""),
                10 => {
                    let value = if reply {
                        array_get(vm, vm.root_at(root).as_ptr().unwrap(), idx as usize)
                    } else {
                        JsValue::UNDEFINED
                    };
                    result = self.run(vm, elem.unwrap(), child_depth, base + idx, value);
                }
                11 => {
                    let def = field();
                    let value = if reply {
                        let key = vm.roots.atoms.intern(self.plan.str(def.name));
                        get_prop_by_atom(vm, vm.root_at(root), key)
                    } else {
                        JsValue::UNDEFINED
                    };
                    result = self.run(vm, def.ty, child_depth, base + idx, value);
                }
                12 => {
                    let p = vm.root_at(root).as_ptr().unwrap();
                    result = array_push(vm, p, result?)
                        .map(|_| JsValue::UNDEFINED)
                        .map_err(|_| problem(25));
                }
                13 => {
                    let name = self.plan.str(field().name);
                    let atom = vm.roots.atoms.intern(name);
                    let p = vm.root_at(root).as_ptr().unwrap();
                    result = put_own_prop_unchecked(vm, p, atom, result?)
                        .map(|_| JsValue::UNDEFINED)
                        .map_err(|_| note(26, 0, 0, name, ""));
                }
                14 => result = Err(note(27, idx as u64, 0, "", &result.unwrap_err())),
                15 => {
                    result = Err(note(
                        28,
                        0,
                        0,
                        self.plan.str(field().name),
                        &result.unwrap_err(),
                    ))
                }
                16 => {
                    result = Ok(vm.root_at(root));
                    vm.pop_roots(root);
                }
                17 => vm.pop_roots(root),
                20 => {
                    let msg = match action {
                        12 => note(12, ty.0 as u64, 0, "", ""),
                        15 => note(15, kind as u64, 0, &self.input.unwrap().describe(node), ""),
                        16 | 18..=20 => note(action, 0, 0, &vm.format_value(val), ""),
                        _ => problem(action),
                    };
                    result = Err(msg);
                }
                _ => unreachable!(),
            }
        }
    }
}

pub fn decode_call_args_to_js(
    vm: &mut Vm,
    plan: &Plan,
    param_types: &[TypesId],
    raw_args: &[u8],
) -> Result<Vec<JsValue>, String> {
    let n = param_types.len().try_into().unwrap();
    let args = Arguments::read(raw_args, n)?;
    let mut walk = Traversal {
        plan,
        input: Some(&args),
        output: Vec::new(),
    };
    let saved = vm.roots.handles.len();
    let mut out = Vec::new();
    let mut value = Ok(JsValue::UNDEFINED);
    let mut cursor = [0];
    let mut step = 0;
    loop {
        step = ffi::tui_wire_batch(step, value.is_ok(), n, &mut cursor).unwrap();
        let i = cursor[0] as usize;
        match step {
            0 => return value.map(|_| out),
            1 => value = walk.run(vm, param_types[i], 0, cursor[0], JsValue::UNDEFINED),
            2 => {
                vm.push_root(*value.as_ref().unwrap());
            }
            3 => out.push(vm.root_at(saved + i)),
            4 => vm.pop_roots(saved),
            _ => unreachable!(),
        }
    }
}

pub fn encode_js_result_to_plan_bytes(
    vm: &mut Vm,
    plan: &Plan,
    val: JsValue,
    ty: TypesId,
) -> Result<Vec<u8>, String> {
    let mut walk = Traversal {
        plan,
        input: None,
        output: Vec::new(),
    };
    walk.run(vm, ty, 0, 0, val)?;
    Ok(walk.output)
}
