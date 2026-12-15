fn ibc_end() {
    let end = crate::k::ibx_ibc_end(view.bytes).unwrap();
    (end != 0).then_some(end as usize)
}

fn turn_fuel_budget() {
    crate::k::ibx_turn_fuel(self.config.runaway_timeout_ms).unwrap()
}

fn one_line() {
    crate::message_bytes(text, false)
}

fn reply_fault() {
    RuntimeFault::RuntimeError {
        detail: crate::message_bytes(&detail, true),
    }
}

fn exc_fault() {
    match crate::k::ibx_exc(timed_out, oom).unwrap() {
        1 => RuntimeFault::TurnTimeout {
            timeout_ms: config.runaway_timeout_ms,
        },
        2 => RuntimeFault::MemoryLimitExceeded {
            limit_bytes: config.memory_limit_bytes,
        },
        _ => RuntimeFault::RuntimeError { detail: msg },
    }
}
fn unwrap_promise() {
    let p = val.as_ptr().and_then(|ptr| unsafe {
        let raw = vm.heap.ptr_to_raw(ptr);
        let hdr = *(raw as *const CellHeader);
        if hdr.kind() == Some(CellKind::Promise) {
            let cell = &*(raw as *const PromiseCell);
            Some((cell.header.aux(), cell.result))
        } else {
            None
        }
    });
    let action = k::ibx_promise(
        p.is_some(),
        p.map_or(0, |x| x.0 as u32),
        PROMISE_FULFILLED as u32,
        PROMISE_REJECTED as u32,
    )
    .unwrap();
    match action {
        0 => Ok(val),
        1 => Ok(vm.unpack_small_value(p.unwrap().1)),
        2 => {
            let inner = vm.unpack_small_value(p.unwrap().1);
            let (msg, timed, oom) = exc_facts(vm, inner);
            Err(exc_fault(config, msg, timed, oom))
        }
        3 => Err(RuntimeFault::UnsettledMicrotask {
            detail: format!("export `{export}` returned an unsettled Promise"),
        }),
        _ => unreachable!(),
    }
}
