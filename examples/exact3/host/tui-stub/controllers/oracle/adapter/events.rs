type SurfaceLogs = std::sync::Mutex<Vec<(bool, String)>>;

fn listener_array(
    vm: &mut Vm,
    registry: usize,
    bucket: &str,
    id: Option<&str>,
) -> Result<HeapPtr32, JsValue> {
    let (mut last, mut ok) = (0, true);
    let mut container = JsValue::UNDEFINED;
    let (mut base, mut slot) = (0, 0);
    let mut out = None;
    loop {
        last = ffi::tui_surface_list(last, id.is_some(), ok).unwrap();
        match last {
            0 => return Ok(out.unwrap()),
            1 => {
                let key = vm.roots.atoms.intern(bucket);
                container = get_prop_by_atom(vm, vm.root_at(registry), key);
                out = container.as_ptr();
                ok = out.is_some();
            }
            2 => {
                let key = vm.roots.atoms.intern(id.unwrap());
                out = get_prop_by_atom(vm, container, key).as_ptr();
                ok = out.is_some();
            }
            3 => {
                base = vm.push_root(container);
                ok = match alloc_array(vm, 0, ElementsKind::PackedValues) {
                    Ok(ptr) => {
                        slot = vm.push_root(JsValue::from_object(ptr));
                        true
                    }
                    Err(_) => false,
                };
            }
            4 => {
                let atom = vm.roots.atoms.intern(id.unwrap());
                let ptr = vm.root_at(base).as_ptr().unwrap();
                ok = put_own_prop_unchecked(vm, ptr, atom, vm.root_at(slot)).is_ok();
            }
            5 => {
                out = vm.root_at(slot).as_ptr();
                vm.pop_roots(base);
            }
            6..=8 => return Err(surface_error(vm, last)),
            _ => unreachable!(),
        }
    }
}

fn deliver<T>(
    vm: &mut Vm,
    hook: u32,
    items: &[T],
    logs: &SurfaceLogs,
    name: impl Fn(&T) -> &str,
    build: impl Fn(&mut Vm, &T) -> Result<JsValue, JsValue>,
) {
    let registry = SURFACE_CTX.with(|c| c.borrow().as_ref().map(|ctx| ctx.session[2] as usize));
    let (mut step, mut ready) = (0, registry.is_some());
    let mut pos = [0; 2];
    let (mut base, mut array, mut arg, mut callback) = (0, 0, 0, 0);
    let mut value = JsValue::UNDEFINED;
    let mut thrown = JsValue::UNDEFINED;
    let mut len = 0;
    loop {
        step =
            ffi::tui_surface_event(hook, step, ready, items.len() as u64, len, &mut pos).unwrap();
        ready = true;
        match step {
            0 => return,
            1 => match build(vm, &items[pos[0] as usize]) {
                Ok(v) => {
                    base = vm.push_root(v);
                    arg = base
                }
                Err(_) => ready = false,
            },
            2 | 3 => {
                let atom = vm.roots.atoms.intern(&surface_name(step + 6));
                let map = get_prop_by_atom(vm, vm.root_at(registry.unwrap()), atom);
                let key = vm.roots.atoms.intern(name(&items[pos[0] as usize]));
                let list = get_prop_by_atom(vm, map, key);
                ready = list.is_object();
                if ready {
                    base = vm.push_root(list);
                }
            }
            4 => {
                let key = vm.roots.atoms.intern(&surface_name(2));
                value = get_prop_by_atom(vm, vm.root_at(registry.unwrap()), key);
                ready = value.as_ptr().is_some();
            }
            5 | 6 => match build(vm, &items[pos[0] as usize]) {
                Ok(v) => {
                    arg = vm.push_root(v);
                    value = vm.root_at(base);
                    ready = value.as_ptr().is_some()
                }
                Err(_) => ready = false,
            },
            7 => {
                array = vm.push_root(JsValue::from_object(value.as_ptr().unwrap()));
                len = array_len(vm, vm.root_at(array).as_ptr().unwrap()) as u64;
            }
            8 => {
                value = array_get(vm, vm.root_at(array).as_ptr().unwrap(), pos[1] as usize);
                ready = value.is_object();
            }
            9 => {
                callback = vm.push_root(value);
                if let Err(e) =
                    vm.call_value(vm.root_at(callback), JsValue::UNDEFINED, &[vm.root_at(arg)])
                {
                    thrown = e;
                    ready = false;
                }
            }
            10 => {
                let report = vm.inspect_thrown(thrown);
                logs.lock()
                    .unwrap()
                    .push((true, surface_text(40, &report.format_with_stack())));
            }
            11 => vm.pop_roots(callback),
            12 | 15 => continue,
            13 => vm.pop_roots(array),
            14 => vm.pop_roots(base),
            _ => unreachable!(),
        }
    }
}

pub fn dispatch_capabilities_changed(vm: &mut Vm, caps: TerminalCapabilities, logs: &SurfaceLogs) {
    deliver(vm, 1, &[caps], logs, |_| "", |vm, c| build_caps_obj(vm, *c));
}
pub fn dispatch_surfaces_changed(
    vm: &mut Vm,
    changed: &[(String, SurfaceGeometry)],
    logs: &SurfaceLogs,
) {
    deliver(
        vm,
        2,
        changed,
        logs,
        |p| &p.0,
        |vm, p| build_geom_obj(vm, p.1),
    );
}
pub fn dispatch_surfaces_presented(vm: &mut Vm, acks: &[(String, PresentAck)], logs: &SurfaceLogs) {
    deliver(vm, 3, acks, logs, |p| &p.0, |vm, p| build_ack_obj(vm, p.1));
}
