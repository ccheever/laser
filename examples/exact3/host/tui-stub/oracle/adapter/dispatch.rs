fn session<T>(f: impl FnOnce(&mut HotReloadCtx) -> T) -> T {
    HOT_CTX.with(|c| f(c.borrow_mut().as_mut().expect("HOT_CTX")))
}

fn dispatch_hot_native(
    vm: &mut Vm,
    _this: JsValue,
    args: &[JsValue],
    op: u16,
) -> Result<JsValue, JsValue> {
    let arg = |i| args.get(i).copied().unwrap_or(JsValue::UNDEFINED);
    let mut value = Ok(JsValue::UNDEFINED);
    let mut key = String::new();
    let mut number = -1.0;
    let (mut root, mut migrate, mut bag, mut listeners, mut unsub, mut index) = (0, 0, 0, 0, 0, 0);
    let (mut generation, mut ticket, mut event) = (0, 0, 0);
    let mut mode = OverlayMode::Auto;
    let mut timer = None;
    let mut interval = false;
    let mut snapshots = Vec::new().into_iter();
    let mut snapshot = None;
    let (mut last, mut answer) = (0, 0);
    loop {
        let cmd = ffi::tui_dispatch(u32::from(op), last, answer, number).unwrap();
        last = cmd;
        answer = 1;
        match cmd {
            0 => return value,
            1 => {
                root = vm.push_root(arg(1));
                migrate = vm.push_root(arg(2));
                match to_string_val(vm, arg(0)) {
                    Ok(s) => key = s,
                    Err(e) => {
                        value = Err(e);
                        answer = 0;
                    }
                }
            }
            2 => {
                bag = session(|c| c.r_state_bag);
                let atom = vm.roots.atoms.intern(&key);
                let v = get_prop_by_atom(vm, vm.root_at(bag), atom);
                answer = ffi::tui_hot_state(
                    !v.is_undefined(),
                    vm.root_at(root).is_object(),
                    vm.root_at(migrate).is_object(),
                )
                .unwrap();
                value = Ok(v);
            }
            3 => {
                value = vm.call_value(vm.root_at(root), JsValue::UNDEFINED, &[]);
                answer = u32::from(value.is_ok());
            }
            4 => {
                let prev = vm.push_root(value?);
                value = vm.call_value(vm.root_at(migrate), JsValue::UNDEFINED, &[vm.root_at(prev)]);
                answer = u32::from(value.is_ok());
            }
            5 => {
                let created = vm.push_root(value?);
                set_prop(vm, bag, &key, vm.root_at(created))?;
                value = Ok(vm.root_at(created));
            }
            6 => answer = u32::from(set_prop(vm, bag, &key, value?).is_ok()),
            7 => {
                let atom = vm.roots.atoms.intern(&key);
                value = Ok(get_prop_by_atom(vm, vm.root_at(bag), atom));
            }
            8 => vm.pop_roots(root),
            9 => value = Err(missing(vm, op)),
            20 => admit(vm, op, arg(0).is_object())?,
            21..=23 => session(|c| {
                answer = c.step([5, 6, 17][(cmd - 21) as usize], 0);
                generation = c.session[1];
                listeners = c.r_status_listeners;
                unsub = c.r_unsub_fn;
            }),
            24 => {
                let r = vm.push_root(arg(0));
                let res = vm.call_value(vm.root_at(r), JsValue::UNDEFINED, &[]);
                vm.pop_roots(r);
                res?;
            }
            25 | 26 => {
                let pin = vm.pin_host_root(arg(0), generation as u32);
                session(|c| match cmd {
                    25 => c.on_commits.add(generation, pin),
                    _ => c.disposers.add(generation, pin),
                });
            }
            27 => {
                let r = vm.push_root(arg(0));
                let ptr = vm.root_at(listeners).as_ptr().unwrap();
                index = array_len(vm, ptr);
                array_push(vm, ptr, vm.root_at(r))
                    .map_err(|_| make_err(vm, "OOM pushing status listener"))?;
                vm.pop_roots(r);
                session(|c| c.status_listener_gens.add(generation, index));
            }
            28 => {
                let atom = vm.roots.atoms.intern("bind");
                let f = vm.root_at(unsub);
                let bind = get_prop_by_atom(vm, f, atom);
                value = vm.call_value(
                    bind,
                    f,
                    &[JsValue::UNDEFINED, JsValue::from_f64(index as f64)],
                );
            }
            29 => value = Ok(vm.root_at(unsub)),
            35 => value = build_status_obj(vm, &session(|c| c.status.view())),
            36 => number = arg(0).as_f64().unwrap_or(-1.0),
            37 => {
                let arr = HOT_CTX.with(|c| c.borrow().as_ref().map(|ctx| ctx.r_status_listeners));
                if let Some(ptr) = arr.and_then(|r| vm.root_at(r).as_ptr()) {
                    let _ = array_delete(vm, ptr, number as usize);
                }
            }
            40 => {
                answer = HOT_CTX.with(|c| c.borrow_mut().as_mut().map_or(0, |ctx| ctx.step(10, 0)))
            }
            41 => {
                let v = arg(0);
                let tag = match v.as_bool() {
                    Some(false) => 2,
                    Some(true) => 3,
                    None if v.is_undefined() => 0,
                    None if v.is_null() => 1,
                    None => 4,
                };
                session(|c| c.status.edit(3, tag));
            }
            42 => session(|c| {
                let _ = c.event_tx.send(WorkerReloadEvent::SetAutoReload {
                    enabled: c.status.words[2] != 0,
                });
            }),
            43 => key = to_string_val(vm, arg(0)).map_err(|_| missing(vm, op))?,
            44 => mode = OverlayMode::parse_strict(&key).map_err(|e| make_err(vm, &e))?,
            45 => answer = session(|c| c.step(16, 0)),
            46 => session(|c| c.status.edit(4, mode as u64)),
            47 => session(|c| {
                let _ = c.event_tx.send(WorkerReloadEvent::SetOverlay {
                    mode: c.status.overlay(),
                });
            }),
            48 | 60 => session(|c| (c.wake)()),
            50 => key = to_string_val(vm, arg(0)).unwrap_or_default(),
            51 => {
                let p = alloc_promise(vm).map_err(|_| make_err(vm, "OOM allocating Promise"))?;
                root = vm.push_root(JsValue::from_object(p));
            }
            52..=54 => session(|c| {
                event = c.step(cmd - 45, 0);
                ticket = c.session[4];
                answer = event;
            }),
            55 => {
                let err = missing(vm, op);
                let ptr = vm.root_at(root).as_ptr().unwrap();
                let _ = settle_promise(vm, ptr, PROMISE_REJECTED_STATE, err);
            }
            56 => {
                let pin = vm.pin_host_root(vm.root_at(root), ticket as u32);
                session(|c| c.pending_promises.add(ticket, pin));
                answer = event;
            }
            57..=59 => {
                let req_id = ticket;
                let ev = match cmd {
                    57 => WorkerReloadEvent::RequestReload { req_id },
                    58 => WorkerReloadEvent::RequestRollback { req_id },
                    _ => WorkerReloadEvent::ResetKernel {
                        req_id,
                        name: std::mem::take(&mut key),
                    },
                };
                answer = session(|c| u32::from(c.event_tx.send(ev).is_ok()));
            }
            61 => {
                value = Ok(vm.root_at(root));
                vm.pop_roots(root);
            }
            70 | 71 => session(|c| {
                interval = cmd == 71;
                let original = [&c.orig_set_timeout, &c.orig_set_interval][(cmd - 70) as usize];
                let function = original.as_ref().and_then(|h| vm.read_host_root(h));
                answer = u32::from(function.is_some());
                timer = Some((function, c.step(13, 0)));
                generation = c.session[1];
            }),
            72 => value = Err(missing(vm, op)),
            73 => {
                let (function, stage) = timer.take().unwrap();
                value = Ok(vm.call_value(function.unwrap(), JsValue::UNDEFINED, args)?);
                answer = stage;
            }
            74 => {
                let pin = vm.pin_host_root(value?, generation as u32);
                HOT_CTX.with(|c| {
                    if let Some(ctx) = c.borrow_mut().as_mut() {
                        ctx.staging_timers.add(generation, (interval, pin));
                    }
                });
            }
            80 => answer = session(|c| c.session[0] as u32),
            81 => snapshots = session(|c| c.kernel_metrics.clone()).snapshot().into_iter(),
            82 => {
                let p = alloc_array(vm, snapshots.len(), ElementsKind::PackedValues)
                    .map_err(|_| make_err(vm, "OOM allocating kernels array"))?;
                root = vm.push_root(JsValue::from_object(p));
            }
            83 => {
                snapshot = snapshots.next();
                answer = u32::from(snapshot.is_some());
            }
            84 => {
                let item = build_kernel_obj(vm, &snapshot.take().unwrap())?;
                let ptr = vm.root_at(root).as_ptr().unwrap();
                array_push(vm, ptr, item).map_err(|_| make_err(vm, "OOM pushing kernel status"))?;
            }
            85 => {
                value = Ok(vm.root_at(root));
                vm.pop_roots(root);
            }
            _ => unreachable!(),
        }
    }
}
