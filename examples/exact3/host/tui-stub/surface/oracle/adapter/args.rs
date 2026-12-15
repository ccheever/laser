struct Arguments {
    header: Vec<u64>,
    data: Vec<u64>,
    text: Vec<u8>,
}

impl Arguments {
    fn read(raw: &[u8], arity: usize) -> Result<Self, String> {
        use exact_plan::PlanError as E;
        let size = raw.len().min(64);
        let mut out = Self {
            header: vec![0; size],
            data: vec![0; size],
            text: vec![0; size],
        };
        for _ in 0..2 {
            let mut progress = [0; 4];
            let status = ffi::tui_args(
                raw,
                arity.try_into().unwrap(),
                &mut progress,
                &mut out.header,
                &mut out.data,
                &mut out.text,
            )
            .unwrap();
            let [_, x, y, n] = progress;
            let error = match status {
                0 => return Ok(out),
                1 => E::Truncated {
                    needed: x as usize,
                    available: y as usize,
                },
                10 => E::BadCount(x as u32),
                11 => E::BadUtf8,
                16 => E::UnknownValueTag(x as u8),
                17 => E::NonFiniteValue,
                18 => E::ValueTooDeep,
                0xfffffffe => return Err(format!("expected {arity} argument(s), got {n}")),
                0xfffffffd => {
                    out.header.resize(x as usize, 0);
                    out.data.resize(x as usize, 0);
                    out.text.resize(y as usize, 0);
                    continue;
                }
                _ => return Err("argument storage exhausted".into()),
            };
            return Err(format!("decode call args: {error:?}"));
        }
        Err("argument storage exhausted".into())
    }

    fn tag(&self, i: usize) -> u32 {
        (self.header[i] >> 32) as u32
    }
    fn range(&self, i: usize) -> std::ops::Range<usize> {
        let start = self.data[i] as usize;
        start..start + self.header[i] as u32 as usize
    }
    fn string(&self, i: usize) -> &str {
        std::str::from_utf8(&self.text[self.range(i)]).unwrap()
    }

    // Match Plan's Debug format only on a type mismatch. The ordinary
    // path builds JS heap objects directly from K's borrowed columns.
    fn diagnostic(&self, i: usize) -> PlanValue {
        match self.tag(i) {
            0 => PlanValue::Number(f64::from_bits(self.data[i])),
            1 => PlanValue::Bool(self.data[i] != 0),
            2 => PlanValue::str(self.string(i)),
            3 => PlanValue::Unit,
            4 => PlanValue::Option(None),
            5 => PlanValue::Option(Some(Rc::new(self.diagnostic(self.data[i] as usize)))),
            6 => PlanValue::list(self.range(i).map(|child| self.diagnostic(child)).collect()),
            7 => PlanValue::record(self.range(i).map(|child| self.diagnostic(child)).collect()),
            _ => unreachable!(),
        }
    }

    fn to_js(
        &self,
        vm: &mut Vm,
        plan: &Plan,
        i: usize,
        ty: TypesId,
        depth: usize,
    ) -> Result<JsValue, String> {
        let action = wire_action(plan, ty, depth, false, self.tag(i), 0)?;
        let row = &plan.types[ty.0 as usize];
        match action {
            0 => Ok(JsValue::from_f64(f64::from_bits(self.data[i]))),
            1 => Ok(JsValue::from_bool(self.data[i] != 0)),
            2 => vm
                .alloc_str(self.string(i))
                .map(JsValue::from_string)
                .map_err(|_| "OOM allocating string".into()),
            3 | 4 => Ok(JsValue::NULL),
            5 => self.to_js(
                vm,
                plan,
                self.data[i] as usize,
                row.elem.unwrap(),
                depth + 1,
            ),
            6 | 7 => {
                let ptr = if action == 6 {
                    alloc_array(
                        vm,
                        self.range(i).len(),
                        ibex_heap::ElementsKind::PackedValues,
                    )
                    .map_err(|_| "OOM allocating array")?
                } else {
                    alloc_object_with_proto(
                        vm,
                        vm.roots.intrinsics.object_proto,
                        row.fields.len.max(1) as u16,
                    )
                    .map_err(|_| "OOM allocating object")?
                };
                let root = vm.push_root(JsValue::from_object(ptr));
                let result = (|| {
                    if action == 6 {
                        for child in self.range(i) {
                            let value =
                                self.to_js(vm, plan, child, row.elem.unwrap(), depth + 1)?;
                            let ptr = vm.root_at(root).as_ptr().unwrap();
                            array_push(vm, ptr, value).map_err(|_| "OOM pushing array element")?;
                        }
                    } else {
                        let start = row.fields.start as usize;
                        let fields = &plan.fields[start..start + row.fields.len as usize];
                        for (field, child) in fields.iter().zip(self.range(i)) {
                            let value = self.to_js(vm, plan, child, field.ty, depth + 1)?;
                            let name = plan.str(field.name);
                            let atom = vm.roots.atoms.intern(name);
                            let ptr = vm.root_at(root).as_ptr().unwrap();
                            put_own_prop_unchecked(vm, ptr, atom, value)
                                .map_err(|_| format!("OOM setting field `{name}`"))?;
                        }
                    }
                    Ok(vm.root_at(root))
                })();
                vm.pop_roots(root);
                result
            }
            15 => Err(format!(
                "plan arg type mismatch: expected {:?}, got {:?}",
                row.kind,
                self.diagnostic(i)
            )),
            _ => unreachable!(),
        }
    }
}

pub fn decode_call_args_to_js(
    vm: &mut Vm,
    plan: &Plan,
    param_types: &[TypesId],
    raw_args: &[u8],
) -> Result<Vec<JsValue>, String> {
    let args = Arguments::read(raw_args, param_types.len())?;
    let saved = vm.roots.handles.len();
    let result = (|| {
        for (i, &ty) in param_types.iter().enumerate() {
            let v = args.to_js(vm, plan, i, ty, 0)?;
            vm.push_root(v);
        }
        Ok((0..param_types.len())
            .map(|i| vm.root_at(saved + i))
            .collect())
    })();
    vm.pop_roots(saved);
    result
}
