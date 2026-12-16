fn surface_buffer(vm: &mut Vm, value: JsValue) -> Result<Arc<[u8]>, JsValue> {
    // Inspect the borrowed VM cell only during this call. Copy the
    // external loan before coercing any option, which can run JS.
    let (kind, bytes) = unsafe {
        match value.as_ptr().filter(|_| value.is_object()) {
            None => (0, None),
            Some(ptr) => {
                let raw = vm.heap.ptr_to_raw(ptr);
                match (*(raw as *const CellHeader)).kind() {
                    Some(CellKind::TypedArray) => {
                        let ta = &*(raw as *const TypedArrayCell);
                        (
                            1,
                            if is_typed_array_detached(vm, ta) {
                                None
                            } else {
                                vm.heap.ept.resolve_subslice(
                                    ta.ept_handle,
                                    ibex_heap::EPT_KIND_BUFFER,
                                    ta.byte_offset as usize,
                                    ta.byte_len as usize,
                                )
                            },
                        )
                    }
                    Some(CellKind::ArrayBuffer) => {
                        let ab = &*(raw as *const ArrayBufferCell);
                        (
                            2,
                            vm.heap.ept.resolve_subslice(
                                ab.ept_handle,
                                ibex_heap::EPT_KIND_BUFFER,
                                0,
                                ab.header.extra as usize,
                            ),
                        )
                    }
                    _ => (0, None),
                }
            }
        }
    };
    let src = bytes.unwrap_or_default();
    let mut dst = vec![0; src.len()];
    let code = ffi::tui_surface_buffer(kind, bytes.is_some(), src, &mut dst).unwrap();
    match code {
        1 => Ok(dst.into()),
        20..=22 => Err(make_err(vm, &surface_name(code))),
        _ => unreachable!(),
    }
}

fn surface_option(vm: &mut Vm, options: JsValue, key: u32) -> Option<JsValue> {
    if ffi::tui_surface_option(options.is_object(), false).unwrap() == 0 {
        return None;
    }
    let atom = vm.roots.atoms.intern(&surface_text(key, ""));
    let v = get_prop_by_atom(vm, options, atom);
    (ffi::tui_surface_option(true, v.is_null() || v.is_undefined()).unwrap() == 2).then_some(v)
}
fn mount(vm: &mut Vm, options: JsValue) -> Option<u64> {
    let n = surface_option(vm, options, 19)?.as_f64()?;
    let mut word = [0];
    ffi::tui_surface_mount(n, &mut word)
        .unwrap()
        .then_some(word[0])
}

fn dispatch_surface_native(
    vm: &mut Vm,
    this: JsValue,
    args: &[JsValue],
    op: u16,
) -> Result<JsValue, JsValue> {
    let (store, wake, mut state) = SURFACE_CTX.with(|c| {
        let b = c.borrow();
        let ctx = b.as_ref().expect("SURFACE_CTX installed");
        (ctx.store.clone(), ctx.wake.clone(), ctx.session)
    });
    let [_, _, registry, bag, unsub] = state.map(|x| x as usize);
    let arg = |i| args.get(i).copied().unwrap_or(JsValue::UNDEFINED);
    let dimension = |i| arg(i).as_f64().unwrap_or(0.0);
    let mut result = Ok(JsValue::UNDEFINED);
    let (mut step, mut answer) = (0, 0);
    let (mut id, mut bucket) = (String::new(), String::new());
    let mut key = None;
    let (mut root, mut r_bucket, mut r_key) = (0, 0, 0);
    let mut payload = None;
    let mut opts = [None, None, None];
    let (mut frame, mut generation) = (None, None);
    let mut index = -1.0;
    let mut before = 0;
    let mut ack = PresentAck {
        dropped: true,
        ..Default::default()
    };
    let mut list = None;
    loop {
        step = ffi::tui_surface_route(u32::from(op), step, answer, index).unwrap();
        answer = 1;
        match step {
            0 => return result,
            1 => result = build_caps_obj(vm, store.capabilities()),
            2 => {
                id = to_string_val(vm, arg(0))?;
                answer = surface_accept(vm, &mut state, op, id.len() as u64)?;
                let _ = store.register(&id);
            }
            3 | 19 => wake(),
            4 => {
                let ptr = alloc_object_with_proto(vm, vm.roots.intrinsics.object_proto, 7)
                    .map_err(|_| surface_error(vm, 10))?;
                let r = vm.push_root(JsValue::from_object(ptr));
                for (field, name) in surface_fields(2) {
                    let v = if field == 10 {
                        alloc_str(vm, &id)?
                    } else {
                        let atom = vm.roots.atoms.intern(&name);
                        get_prop_by_atom(vm, vm.root_at(bag), atom)
                    };
                    set_prop(vm, r, &name, v)?;
                }
                result = Ok(vm.root_at(r));
                vm.pop_roots(r);
            }
            5 => {
                surface_accept(vm, &mut state, 4, u64::from(this.is_object()))?;
                let atom = vm.roots.atoms.intern(&surface_text(14, ""));
                let v = get_prop_by_atom(vm, this, atom);
                id = to_string_val(vm, v)?;
            }
            6 => result = build_geom_obj(vm, store.geometry(&id)),
            7 => {
                root = vm.push_root(arg(3));
                match surface_buffer(vm, arg(2)) {
                    Ok(bytes) => payload = Some(bytes),
                    Err(e) => {
                        answer = 0;
                        result = Err(e);
                    }
                }
            }
            8..=10 => {
                let v = surface_option(vm, vm.root_at(root), step + 8);
                opts[(step - 8) as usize] = v.map(|v| to_string_val(vm, v)).transpose()?;
            }
            11 => vm.pop_roots(root),
            12 => {
                generation = mount(vm, arg(3));
                payload = Some(surface_buffer(vm, arg(2))?);
            }
            13 => {
                let data = payload.take().unwrap();
                frame = Some(match op {
                    OP_PRESENT_PIXELS => {
                        generation = mount(vm, vm.root_at(root));
                        vm.pop_roots(root);
                        SurfaceFrame::Pixels(pixel_fields(
                            vm,
                            dimension(0),
                            dimension(1),
                            data,
                            std::mem::take(&mut opts),
                        )?)
                    }
                    OP_PRESENT_CELLS => {
                        SurfaceFrame::Cells(cell_fields(vm, dimension(0), dimension(1), data)?)
                    }
                    _ => unreachable!(),
                });
            }
            14 => answer = surface_step(&mut state, op, 0, 0),
            15 => result = build_ack_obj(vm, ack),
            16 => before = store.generation(),
            17 | 18 => {
                if step == 17 {
                    store.clear(&id);
                } else {
                    ack = store.present(&id, frame.take().unwrap(), generation);
                }
                answer = surface_step(&mut state, 1, before, store.generation());
            }
            20 => {
                bucket = surface_name(surface_accept(
                    vm,
                    &mut state,
                    op,
                    u64::from(arg(0).is_object()),
                )?);
                key = (op != 2).then(|| std::mem::take(&mut id));
                root = vm.push_root(arg(0));
            }
            21 => {
                let ptr = listener_array(vm, registry, &bucket, key.as_deref())?;
                index = array_len(vm, ptr) as f64;
                array_push(vm, ptr, vm.root_at(root)).map_err(|_| surface_error(vm, 9))?;
                vm.pop_roots(root);
            }
            22 => SURFACE_CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    ctx.remember(op, &bucket, key.clone(), index as usize)
                }
            }),
            23 => {
                let atom = vm.roots.atoms.intern(&surface_text(15, ""));
                let bind = get_prop_by_atom(vm, vm.root_at(unsub), atom);
                root = vm.push_root(bind);
                let name = alloc_str(vm, &bucket)?;
                r_bucket = vm.push_root(name);
            }
            24 => r_key = vm.push_root(JsValue::NULL),
            25 => {
                let name = alloc_str(vm, key.as_deref().unwrap())?;
                r_key = vm.push_root(name);
            }
            26 => {
                result = vm.call_value(
                    vm.root_at(root),
                    vm.root_at(unsub),
                    &[
                        JsValue::UNDEFINED,
                        vm.root_at(r_bucket),
                        vm.root_at(r_key),
                        JsValue::from_f64(index),
                    ],
                );
                vm.pop_roots(root);
            }
            30 => {
                bucket = to_string_val(vm, arg(0))?;
                index = arg(2).as_f64().unwrap_or(-1.0);
                answer = u32::from(!(arg(1).is_null() || arg(1).is_undefined()));
            }
            31 => key = Some(to_string_val(vm, arg(1))?),
            32 => {
                list = listener_array(vm, registry, &bucket, key.as_deref()).ok();
                answer = u32::from(list.is_some());
            }
            33 => {
                let _ = array_delete(vm, list.unwrap(), index as usize);
            }
            _ => unreachable!(),
        }
    }
}
