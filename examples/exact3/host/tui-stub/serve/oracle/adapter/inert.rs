fn stub_text(code: u32) -> String {
    let mut bytes = [0; 128];
    let n = crate::tui_abi::ffi::tui_serve_stub_text(code, &mut bytes).unwrap() as usize;
    assert!(n > 0 && n <= bytes.len());
    std::str::from_utf8(&bytes[..n]).unwrap().into()
}
fn dispatch_no_net(
    vm: &mut Vm,
    _this: JsValue,
    _args: &[JsValue],
    _op: u16,
) -> Result<JsValue, JsValue> {
    Err(make_error_with_proto(
        vm,
        vm.roots.intrinsics.error_proto,
        "Error",
        &stub_text(8),
    ))
}
pub fn install_serve_tui_api(vm: &mut Vm, _wake_tx: Sender<HostEvent>) -> Result<(), String> {
    let (mut last, mut ok) = (0, true);
    let mut module = 0;
    let mut roots = [0; 3];
    loop {
        last = crate::tui_abi::ffi::tui_serve_stub(last, ok).unwrap();
        ok = true;
        match last {
            0 => return Ok(()),
            1 => {
                static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                module = register_named_external_native(
                    vm,
                    NAME.get_or_init(|| stub_text(1)),
                    dispatch_no_net,
                );
            }
            2 | 3 => {
                match alloc_external_native_fn(vm, &stub_text(last), module, (last - 1) as u16) {
                    Ok(f) => roots[(last - 2) as usize] = vm.push_root(JsValue::from_object(f)),
                    Err(_) => ok = false,
                }
            }
            4 => match vm.get_global(&stub_text(4)).as_ptr() {
                Some(p) => roots[2] = vm.push_root(JsValue::from_object(p)),
                None => ok = false,
            },
            5 | 6 => {
                let key = vm.roots.atoms.intern(&stub_text(last));
                let target = vm.root_at(roots[2]).as_ptr().unwrap();
                let value = vm.root_at(roots[(last - 5) as usize]);
                let _ = put_own_prop_unchecked(vm, target, key, value);
            }
            7 => vm.pop_roots(roots[0]),
            12..=14 => return Err(stub_text(last)),
            _ => unreachable!(),
        }
    }
}

pub fn drain_serve_events(_vm: &mut Vm, _captured_logs: &Arc<Mutex<Vec<(bool, String)>>>) -> bool {
    crate::tui_abi::ffi::tui_serve_stub(8, true).unwrap() != 0
}
pub fn set_serve_reload_state(_active_gen: u64, _staging: bool) {}
pub fn dispose_serve_for_gen(_vm: &mut Vm, _reload_gen: u64) {}
pub fn clear_serve_tui_api(_vm: &mut Vm) {}
