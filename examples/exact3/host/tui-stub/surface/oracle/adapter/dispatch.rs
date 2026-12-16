type Logs = std::sync::Mutex<Vec<(bool, String)>>;

fn dispatch<T>(
    vm: &mut Vm,
    event: u32,
    events: &[(String, T)],
    logs: &Logs,
    build: fn(&mut Vm, T) -> Result<JsValue, JsValue>,
) where
    T: Copy,
{
    let Some(registry) = SURFACE_CTX.with(|c| c.borrow().as_ref().map(|x| x.r_listeners)) else {
        return;
    };
    let bucket = surface_name(event);
    let base = vm.roots.handles.len();
    let mut cursor = [0; 4];
    let (mut arg, mut array, mut callback) = (0, 0, 0);
    let mut thrown = JsValue::UNDEFINED;
    let mut result = 0;
    loop {
        let op =
            ffi::tui_surface_dispatch(&mut cursor, event, events.len() as u64, result).unwrap();
        let i = cursor[1] as usize;
        result = 0;
        match op {
            0 => return,
            1 => {
                if let Ok(value) = build(vm, events[i].1) {
                    arg = vm.push_root(value);
                    result = 1;
                }
            }
            2 => {
                let key = vm.roots.atoms.intern(&bucket);
                let mut value = get_prop_by_atom(vm, vm.root_at(registry), key);
                if event != 2 {
                    let id = vm.roots.atoms.intern(&events[i].0);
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
                logs.lock().unwrap().push((
                    true,
                    format!("surface listener error:\n{}\n", report.format_with_stack()),
                ));
            }
            7 => vm.pop_roots(callback),
            8 => vm.pop_roots(base),
            _ => panic!("invalid surface request {op}"),
        }
    }
}

pub fn dispatch_capabilities_changed(vm: &mut Vm, caps: TerminalCapabilities, logs: &Logs) {
    dispatch(vm, 2, &[(String::new(), caps)], logs, build_caps_obj)
}
pub fn dispatch_surfaces_changed(vm: &mut Vm, changed: &[(String, SurfaceGeometry)], logs: &Logs) {
    dispatch(vm, 8, changed, logs, build_geom_obj)
}
pub fn dispatch_surfaces_presented(vm: &mut Vm, acks: &[(String, PresentAck)], logs: &Logs) {
    dispatch(vm, 9, acks, logs, build_ack_obj)
}
