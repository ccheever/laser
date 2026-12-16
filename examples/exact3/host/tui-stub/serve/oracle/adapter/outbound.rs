// Ibex coercion can run user code. Finish it before borrowing the socket map.
fn handle_op_ws_send(vm: &mut Vm, this: JsValue, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let a_id = vm.roots.atoms.intern("__ws_id");
    let ws_id = get_prop_by_atom(vm, this, a_id).as_f64().unwrap_or(0.0) as u64;
    let data = args.first().copied().unwrap_or(JsValue::UNDEFINED);
    let bytes = read_bytes_val(vm, data);
    let text = bytes
        .is_none()
        .then(|| to_string_val(vm, data))
        .transpose()?;
    let size = bytes
        .as_ref()
        .map_or_else(|| text.as_ref().unwrap().len(), Vec::len);
    SERVE_CTX.with(|cell| {
        let map = cell.borrow();
        let socket = map.as_ref().and_then(|ctx| ctx.sockets.get(&ws_id));
        let tx = socket.and_then(|s| s.outbound_tx.as_ref());
        let counter = socket.and_then(|s| s.outbound_bytes.as_ref());
        let used = tx.and(counter).map_or(0, |c| c.load(Ordering::Relaxed));
        let action = crate::tui_abi::ffi::tui_serve_outbound(
            false,
            bytes.is_some(),
            tx.is_some(),
            counter.is_some(),
            0.0,
            size as u64,
            used as u64,
            socket.map_or(0, |s| s.max_outbound_bytes as u64),
            usize::MAX as u64,
        )
        .unwrap();
        let msg = match action {
            0 => return,
            1 => WsOutbound::Text(text.unwrap()),
            2 => WsOutbound::Binary(bytes.unwrap()),
            _ => unreachable!(),
        };
        counter.unwrap().fetch_add(size, Ordering::AcqRel);
        let _ = tx.unwrap().send(msg);
    });
    Ok(JsValue::UNDEFINED)
}

fn handle_op_ws_close(vm: &mut Vm, this: JsValue, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let a_id = vm.roots.atoms.intern("__ws_id");
    let ws_id = get_prop_by_atom(vm, this, a_id).as_f64().unwrap_or(0.0) as u64;
    let code = args.first().and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
    let reason = match args.get(1).copied() {
        Some(v) if !v.is_undefined() && !v.is_null() => to_string_val(vm, v)?,
        _ => String::new(),
    };
    SERVE_CTX.with(|cell| {
        let map = cell.borrow();
        let socket = map.as_ref().and_then(|ctx| ctx.sockets.get(&ws_id));
        let tx = socket.and_then(|s| s.outbound_tx.as_ref());
        let command = crate::tui_abi::ffi::tui_serve_outbound(
            true,
            false,
            tx.is_some(),
            socket.is_some_and(|s| s.outbound_bytes.is_some()),
            code,
            0,
            0,
            0,
            usize::MAX as u64,
        )
        .unwrap();
        if command != 0 {
            let _ = tx
                .unwrap()
                .send(WsOutbound::Close(command.try_into().unwrap(), reason));
        }
    });
    Ok(JsValue::UNDEFINED)
}
