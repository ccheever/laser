        let next = arm.0 as usize;
        let scoped = self.forest.scoped(next);
        let keeping = self.keep.is_some();
        let mut pending = 0;
        let mut failure = None;
        let mut entered = None;
        loop {
            pending = regions_k::ffi::cr_arm_effect(pending, scoped, keeping, failure.is_none()).unwrap();
            match pending {
                0 => return Ok(()),
                1 => failure = self.outer(prefix.len(), &self.forest.regions[i].subject).err(),
                2 => {
                    let (p, previous, writes) = (self.p, self.previous, self.writes);
                    let programs = &self.forest.initializers;
                    let bodies = programs.arm(next);
                    let (value, index) = (frame.value.clone(), frame.index);
                    let result = within_tracking(
                        core::slice::from_ref(&frame), scope, self.track_owned, |outer| {
                            live.enter_in(previous, writes, context, prefix.clone(), value, index,
                                Some(region), || {
                                    let mut init = Init::<G> {
                                        initializing: BTreeMap::new(),
                                        frame: outer,
                                        gate: PhantomData,
                                    };
                                    INITIALIZE
                                    Ok(init.initializing)
                                })
                        },
                    );
                    match result {
                        Ok(inner) => entered = Some(inner),
                        Err(e) => failure = Some(e),
                    }
                }
                3 | 4 => {
                    let inner = entered.as_ref().unwrap_or(context);
                    frame.context = inner.clone();
                    let link = (pending == 4).then(|| Link { frame: frame.clone(), up: slots.chain });
                    failure = within_tracking(
                        core::slice::from_ref(&frame), scope, self.track_owned, |scope| {
                            self.append((Group::Arm(arm.0), &prefix), scope, inner, live, rows,
                                ScopePath { chain: link.as_ref(), ..slots })
                        },
                    ).err();
                }
                5 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
