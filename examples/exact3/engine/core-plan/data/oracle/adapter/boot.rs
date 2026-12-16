    let (tag, hold, candidate) = match evaluate_active_and_tabs::<DATA>(
        plan, state, &empty, &state.settled_guard_resources, &current, false,
    ) {
        GuardEval::Allow { hold_slot } => (0, hold_slot, None),
        GuardEval::Hold { hold_slot } => (1, hold_slot, None),
        GuardEval::Redirect { router, hold_slot, .. } => (2, hold_slot, Some(router)),
        GuardEval::Refused => (3, None, None),
    };
    let effects = ffi::cp_data_guard_boot(tag).unwrap();
    if effects & 4 != 0 {
        return Err("route guard redirect refused at boot".into());
    }
    if effects & 2 != 0 {
        if let Some(slot) = state.graph.slots.get_mut(router_slot.0 as usize) {
            slot.value = candidate.unwrap();
        }
    }
    if let Some(slot) = hold.and_then(|id| state.graph.slots.get_mut(id.0 as usize)) {
        slot.value = Value::Bool(effects & 1 != 0);
    }
    Ok(())
