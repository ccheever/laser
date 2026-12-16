type Logs = std::sync::Mutex<Vec<(bool, String)>>;

enum Events<'a> {
    Caps(TerminalCapabilities),
    Changes(&'a [(String, SurfaceGeometry)]),
    Presented(&'a [(String, PresentAck)]),
}

fn dispatch(vm: &mut Vm, event: u32, events: Events<'_>, logs: &Logs) {
    let Some((registry, route)) = SURFACE_CTX.with(|c| {
        let mut borrow = c.borrow_mut();
        let ctx = borrow.as_mut()?;
        Some((
            ctx.snapshot()[2] as usize,
            ctx.registry.route(0, event).unwrap(),
        ))
    }) else {
        return;
    };
    let total = match events {
        Events::Caps(_) => 1,
        Events::Changes(items) => items.len(),
        Events::Presented(items) => items.len(),
    };
    let bucket = surface_name(event);
    let mut roots = surface_session();
    assert!(roots.pin(0, vm.roots.handles.len() as u64).unwrap());
    let mut cursor = [0; 4];
    let (mut arg, mut array, mut callback) = (0, 0, 0);
    let mut thrown = JsValue::UNDEFINED;
    let mut result = 0;
    loop {
        let op = ffi::tui_surface_dispatch(&mut cursor, event, total as u64, result).unwrap();
        let i = cursor[1] as usize;
        result = 0;
        match op {
            0 => return,
            1 => {
                let value = match (&events, route) {
                    (Events::Caps(caps), 1) => build_caps_obj(vm, *caps),
                    (Events::Changes(items), 2) => build_geom_obj(vm, items[i].1),
                    (Events::Presented(items), 3) => build_ack_obj(vm, items[i].1),
                    _ => panic!("invalid callback request {route}"),
                };
                if let Ok(value) = value {
                    arg = vm.push_root(value);
                    result = 1;
                }
            }
            2 => {
                let key = vm.roots.atoms.intern(&bucket);
                let mut value = get_prop_by_atom(vm, vm.root_at(registry), key);
                if route != 1 {
                    let key = match &events {
                        Events::Changes(items) => &items[i].0,
                        Events::Presented(items) => &items[i].0,
                        _ => unreachable!(),
                    };
                    let id = vm.roots.atoms.intern(key);
                    value = get_prop_by_atom(vm, value, id);
                }
                if value.is_object() {
                    array = vm.push_root(value);
                    result = 1;
                }
            }
            3 => result = array_len(vm, vm.root_at(array).as_ptr().unwrap()) as u64,
            4 => {
                let ptr = vm.root_at(array).as_ptr().unwrap();
                let cb = array_get(vm, ptr, cursor[2] as usize);
                if cb.is_object() {
                    callback = vm.push_root(cb);
                    assert!(roots.pin(0, callback as u64).unwrap());
                    result = 1;
                }
            }
            5 => {
                if let Err(exc) =
                    vm.call_value(vm.root_at(callback), JsValue::UNDEFINED, &[vm.root_at(arg)])
                {
                    thrown = exc;
                    result = 1;
                }
            }
            6 => {
                let report = vm.inspect_thrown(thrown);
                let stack = report.format_with_stack();
                let cut = stack.floor_char_boundary(stack.len().min(PAGE));
                let mut text = vec![0; cut + 32];
                let n = roots
                    .describe(0, &stack.as_bytes()[..cut], &mut text)
                    .unwrap();
                assert_ne!(n, 0);
                text.truncate((n & 0x7fff_ffff) as usize);
                let newline = text.pop().unwrap();
                text.extend_from_slice(&stack.as_bytes()[cut..]);
                text.push(newline);
                logs.lock()
                    .unwrap()
                    .push((n >> 31 != 0, String::from_utf8(text).unwrap()));
            }
            7 | 8 => {
                let mut base = [0];
                assert!(roots.release(0, &mut base).unwrap());
                vm.pop_roots(base[0] as usize);
                if op == 8 {
                    assert!(roots.pin(0, base[0]).unwrap());
                }
            }
            _ => panic!("invalid surface request {op}"),
        }
    }
}

pub fn dispatch_capabilities_changed(vm: &mut Vm, caps: TerminalCapabilities, logs: &Logs) {
    dispatch(vm, 2, Events::Caps(caps), logs)
}
pub fn dispatch_surfaces_changed(vm: &mut Vm, changed: &[(String, SurfaceGeometry)], logs: &Logs) {
    dispatch(vm, 8, Events::Changes(changed), logs)
}
pub fn dispatch_surfaces_presented(vm: &mut Vm, acks: &[(String, PresentAck)], logs: &Logs) {
    dispatch(vm, 9, Events::Presented(acks), logs)
}
