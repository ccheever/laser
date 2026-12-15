fn abort_signal() {
    let base = vm.roots.handles.len();
    let result = (|| {
        let mut done = 0;
        let mut aborted = false;
        let mut reason = None;
        let mut event = None;
        loop {
            done = crate::k::ibx_abort(done, aborted, !vm.root_at(r_arg).is_undefined()).unwrap();
            match done {
                0 => return Ok(Value::UNDEFINED),
                1 | 5 => aborted = is_aborted(vm, r_sig)?,
                2 => reason = Some(vm.push_root(vm.root_at(r_arg))),
                3 => {
                    let value = new_dom_exception(vm, "aborted", "AbortError")?;
                    reason = Some(vm.push_root(value));
                }
                4 => {
                    let value = new_event(vm, "abort")?;
                    event = Some(vm.push_root(value));
                }
                6 => {
                    let record = signal_record(vm, r_sig)?;
                    array_set(vm, record, REASON_SLOT, vm.root_at(reason.unwrap()))
                        .map_err(|_| oom(vm))?;
                }
                7 => {
                    let record = signal_record(vm, r_sig)?;
                    array_set(vm, record, ABORTED_SLOT, Value::TRUE).map_err(|_| oom(vm))?;
                }
                8 => {
                    et_dispatch(vm, r_sig, event.unwrap())?;
                }
                _ => unreachable!(),
            }
        }
    })();
    vm.pop_roots(base);
    result
}
