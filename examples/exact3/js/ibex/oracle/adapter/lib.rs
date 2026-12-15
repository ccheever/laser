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
