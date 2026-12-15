            let mut state = [0; 6];
            let mut action = crate::gc::gc_proof_begin(&mut state, ticks).unwrap();
            let mut opened: Option<Sim> = None;
            let mut loaded: Option<Sim> = None;
            let mut keys = Vec::new();
            let mut projection = Vec::new();
            let mut mismatch = None;
            loop {
                let mut value = 0;
                match action {
                    0 => return Ok(()),
                    1 => value = self.tick().0,
                    2 => opened = Some(self.checkpoint().open()),
                    3 => opened.as_mut().unwrap().world.scratch = Default::default(),
                    4 => loaded = Some(self.order_copy()),
                    5 => loaded.as_mut().unwrap().world.scratch = Default::default(),
                    6 => loaded.as_mut().unwrap().step(1),
                    7 => opened.as_mut().unwrap().step(1),
                    8 => self.step(1),
                    9 => value = self.hash(),
                    10 => value = loaded.as_mut().unwrap().hash(),
                    11 => {
                        value = opened.as_mut().unwrap().hash();
                        keys.resize(self.world.scratch.slots.len(), 0);
                        self.world.scratch.project(&mut projection);
                    }
                    12 => {
                        let slots = &self.world.scratch.slots;
                        mismatch = Some(ScratchMismatch {
                            tick: Tick(state[2]),
                            types: keys[..(state[5] - 1) as usize].iter()
                                .map(|&key| slots[key as usize].name)
                                .collect(),
                        });
                    }
                    13 => drop(loaded.take().unwrap()),
                    14 => drop(opened.take().unwrap()),
                    15 => return Err(mismatch.unwrap()),
                    _ => panic!("refused scratch proof action"),
                }
                action = crate::gc::gc_proof_finish(
                    &mut state, action, value, &projection, &mut keys,
                ).unwrap();
            }
