        let action=slot.step(1,generation,now_ns,drops_paused);
        let pause=matches!(action,1|3);
        let stored=action==2;
        match action {
            0|1=>released.push(fresh),
            2=>{
                update.serial=slot.delivered;
                released.extend(slot.pending.replace(Pending{update,..fresh}));
            },
            3=>{
                released.extend(slot.pending.take());
                released.push(fresh);
            },
            _=>unreachable!(),
        }
