fn pump_turns() {
    let atom = vm.roots.atoms.intern(pump);
    let mut steps = [0; 2];
    let mut answer = 0;
    let mut callee = JsValue::UNDEFINED;
    let mut thrown = JsValue::UNDEFINED;
    let mut fault = None;
    loop {
        let request = crate::k::ibx_pump(&mut steps, answer).unwrap();
        answer = match request {
            0 => return (Ok(vm.root_at(r_ret)), steps[1]),
            1 => {
                fault = vm.drain_microtasks().err();
                if fault.is_some() { 2 } else { 0 }
            }
            2 => promise_pending(vm, vm.root_at(r_ret)) as u32,
            3 => {
                fault = vm
                    .charge_runtime_fuel(crate::k::ibx_pump_charge().unwrap())
                    .err();
                if fault.is_some() { 2 } else { 0 }
            }
            4 => match get_prop_result(vm, vm.root_at(r_exp), atom, None) {
                Ok(v) => {
                    callee = v;
                    is_callable(vm, v) as u32
                }
                Err(e) => {
                    thrown = e;
                    2
                }
            },
            5 => match vm.call_value(callee, JsValue::UNDEFINED, &[]) {
                Ok(v) => (v == JsValue::TRUE) as u32,
                Err(e) => {
                    thrown = e;
                    2
                }
            },
            6 => return (Err(PumpStop::Vm(fault.unwrap())), steps[1]),
            7 => return (Err(PumpStop::Thrown(thrown)), steps[1]),
            8 => {
                return (
                    Err(PumpStop::Thrown(
                        vm.make_type_error(&format!("{}{pump}`", ibx_text(12))),
                    )),
                    steps[1],
                );
            }
            _ => unreachable!(),
        }
    }
}
fn bind() {
    let mut link = self.0.borrow_mut();
    link.0 = crate::k::ibx_binding(link.0, 1).unwrap();
    link.1 = Some(host);
    BoundCall(self.0.clone())
}
fn drop() {
    let mut link = self.0.borrow_mut();
    link.0 = crate::k::ibx_binding(link.0, 2).unwrap();
    let prior = link.1.take();
    drop(link);
    drop(prior);
}
fn cap() {
    let binding = self.0.clone();
    Box::new(move |vm: &mut Vm, _slot: CapSlot, args: &[JsValue]| {
        let (slot, handle) = binding.borrow().clone();
        let mut request =
            crate::k::ibx_callback(0, crate::k::ibx_binding(slot, 0).unwrap() != 0).unwrap();
        let mut pair = None;
        let mut loan = None;
        let mut text = String::new();
        let mut reply = None;
        loop {
            let answer = match request {
                1 => {
                    let op = string_arg(vm, args, 0);
                    let text = string_arg(vm, args, 1);
                    let action =
                        crate::k::ibx_arguments(args.len() as u64, op.is_some(), text.is_some())
                            .unwrap();
                    pair = op.zip(text);
                    action == 2
                }
                2 => {
                    loan = handle.as_ref().unwrap().try_borrow_mut().ok();
                    loan.is_some()
                }
                3 => {
                    let (op, arg) = pair.take().unwrap();
                    let result = loan.take().unwrap().request(&op, &arg);
                    let ok = result.is_ok();
                    text = result.unwrap_or_else(|e| e);
                    ok
                }
                4 => {
                    reply = vm.alloc_str(&text).ok();
                    reply.is_some()
                }
                5 => return Ok(JsValue::from_string(reply.unwrap())),
                6..=8 => return Err(vm.make_type_error(&ibx_text(request))),
                9 => return Err(vm.make_type_error(&text)),
                10 => return Err(vm.make_range_error(&ibx_text(request))),
                _ => unreachable!(),
            };
            request = crate::k::ibx_callback(request, answer).unwrap();
        }
    })
}
fn install() {
    let name = ibx_text(0);
    let mut stage = 0;
    let mut fault = None;
    let mut minted = None;
    let mut root = None;
    let mut cb = Some(callback);
    loop {
        stage = crate::k::ibx_install(stage, fault.is_some()).unwrap();
        match stage {
            1 => match vm.mint_host_cap(&name, cb.take().unwrap()) {
                Ok(pair) => minted = Some(pair),
                Err(e) => fault = Some(e),
            },
            2 => root = Some(vm.push_root(minted.as_ref().unwrap().0)),
            3 => fault = vm.set_global(&name, vm.root_at(root.unwrap())).err(),
            4 => vm.pop_roots(root.take().unwrap()),
            5 => return Ok(minted.unwrap().1),
            6 => return Err(fault.unwrap()),
            _ => unreachable!(),
        }
    }
}
fn promise_pending() {
    let (promise, pending) = val
        .as_ptr()
        .map(|ptr| {
            let hdr = unsafe { *(vm.heap.ptr_to_raw(ptr) as *const CellHeader) };
            (
                hdr.kind() == Some(CellKind::Promise),
                hdr.aux() == PROMISE_PENDING,
            )
        })
        .unwrap_or_default();
    crate::k::ibx_pending(
        vm.budget_exhausted(),
        vm.memory_exhausted(),
        promise,
        pending,
    )
    .unwrap()
}
