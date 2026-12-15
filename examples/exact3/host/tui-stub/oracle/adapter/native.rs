fn admit(vm: &mut Vm, op: u16, available: bool) -> Result<(), JsValue> {
    let mut dst = [0; 64];
    let n = ffi::tui_admit(u32::from(op), available, &mut dst).unwrap() as usize;
    if n == 0 {
        return Ok(());
    }
    Err(make_err(vm, std::str::from_utf8(&dst[..n]).unwrap()))
}

fn missing(vm: &mut Vm, op: u16) -> JsValue {
    admit(vm, op, false).unwrap_err()
}

fn kernel_mode(vm: &mut Vm, active: bool) -> Result<JsValue, JsValue> {
    let mut dst = [0; 3];
    let n = ffi::tui_kernel_mode(active, &mut dst).unwrap() as usize;
    alloc_str(vm, std::str::from_utf8(&dst[..n]).unwrap())
}
