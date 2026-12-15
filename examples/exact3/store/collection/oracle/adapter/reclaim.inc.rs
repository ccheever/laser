        let mut control = [0; 6];
        let mut command = col_boundary::col_reclaim_begin(
            plan.complete, self.reclaim_steps.into(), u32::try_from(plan.deletes.len()).expect("collection ABI range"), &mut control
        ).unwrap();
        let mut part = None;
        let mut failure = None;
        loop {
            let result = match command {
                1 => {
                    if control[3] != 0 && part.is_none() {
                        if let Some((_,cursor)) = plan.overflow.as_ref() {
                            next.cursor = cursor.clone();
                        }
                        part = Some(deletions(&plan.deletes[..control[4] as usize], None)?);
                    }
                    self.commit(part.as_ref().unwrap_or(&batch),durability(control[1] != 0))
                }
                2 => match self.drain_store() {
                    Ok(()) => {command=1; continue}
                    Err(e) => Err(e),
                },
                3 => break,
                4 => return Err(failure.unwrap()),
                _ => crate::invariant("invalid reclaim command"),
            };
            let reply = match result {
                Ok(()) => 0,
                Err(Refusal::Busy) => 1,
                Err(Refusal::Full) => 2,
                Err(_) => 3,
            };
            failure=result.err();
            command=col_boundary::col_reclaim_reply(&mut control, reply, next.pressured,
                plan.overflow.is_some(), plan.overflow.as_ref().map_or(0, |x|u32::try_from(x.0).expect("collection ABI range"))).unwrap();
        }
        next.pressured = control[3] != 0;
        self.accept_reclaim(id,generation,next,control[0] != 0,u8::try_from(control[5]).expect("bounded reclaim steps"));
