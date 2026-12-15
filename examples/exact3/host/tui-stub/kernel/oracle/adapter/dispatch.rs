use crate::tui_abi::ffi;
fn dispatch_ibx_prelude(
    vm: &mut Vm,
    _this: JsValue,
    args: &[JsValue],
    op: u16,
) -> Result<JsValue, JsValue> {
    let names = [
        "",
        "i32",
        "u32",
        "i53",
        "f64",
        "f32",
        "i8",
        "u8",
        "i16",
        "u16",
        "i32Wrap",
        "u32Wrap",
        "idiv",
        "imod",
        "udiv",
        "umod",
        "idiv53",
        "imod53",
        "checkedDiv",
        "checkedMod",
        "clamp",
        "f64TotalCmp",
    ];
    let Some(&name) = names.get(op as usize).filter(|s| !s.is_empty()) else {
        return Ok(JsValue::UNDEFINED);
    };
    let x = arg_f64(vm, args, 0, name)?;
    let y = args.get(1).and_then(|v| v.as_f64());
    let z = args.get(2).and_then(|v| v.as_f64());
    let mut dst = [0.0];
    let rc = ffi::tui_kernel_numeric(op.into(), x, y.unwrap_or(1.0), z.unwrap_or(1.0), &mut dst)
        .unwrap();
    if rc != 0 {
        let v = if rc >= 16 { y.unwrap() } else { x };
        let detail = match rc % 16 {
            1 => "non-finite number".into(),
            2 => format!("i32 out of range ({v})"),
            3 => format!("u32 out of range ({v})"),
            4 => format!("i53 out of range ({v})"),
            5 => "out of range".into(),
            6 if matches!(op, OP_IDIV | OP_IMOD) => "division by zero or i32 overflow".into(),
            6 => "division by zero".into(),
            _ => unreachable!(),
        };
        return Err(range_err(vm, &format!("{name}: {detail}")));
    }
    if op >= OP_IDIV && y.is_none() || op == OP_CLAMP && z.is_none() {
        return Err(range_err(vm, &format!("{name}: expected number")));
    }
    Ok(JsValue::from_f64(dst[0]))
}
