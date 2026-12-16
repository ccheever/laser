        let action = slot.step(1, generation, now_ns, drops_paused);
        let pause = matches!(action, 1 | 3);
        let stored = action == 2;
        released = match action {
            0 | 1 => [Some(fresh), None],
            2 => {
                update.serial = slot.delivered;
                [slot.pending.replace(Pending { update, ..fresh }), None]
            }
            3 => [slot.pending.take(), Some(fresh)],
            _ => unreachable!(),
        };
