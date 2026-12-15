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
            2 => {
                (!vm.budget_exhausted()
                    && !vm.memory_exhausted()
                    && promise_pending(vm, vm.root_at(r_ret))) as u32
            }
            3 => {
                fault = vm.charge_runtime_fuel(PUMP_FUEL).err();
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
                    Err(PumpStop::Thrown(vm.make_type_error(&format!(
                        "the module exports no pump function `{pump}`"
                    )))),
                    steps[1],
                );
            }
            _ => unreachable!(),
        }
    }
}
