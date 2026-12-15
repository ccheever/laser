        // Storage for the opaque T has the exact type and lifetime of the
        // game. Only the machine can issue a publication or reuse request.
        let slot = std::cell::Cell::new((0, initial));
        move || {
            let advance = |state, event| {
                super::k::gc_frames_fold_step(state, event, slot.get().0).unwrap()
            };
            let mut state = advance(0, 0);
            let mut payload = initial;
            loop {
                match state {
                    1 => {
                        self.column::<C>();
                        state = advance(state, 0);
                    }
                    2 => {
                        self.world.store.query::<&C>().for_each(|row| {
                            state = advance(state, 1);
                            assert_eq!(state, 3);
                            payload = fold(payload, row);
                        });
                        state = advance(state, 2);
                    }
                    4 => return slot.get().1,
                    5 => {
                        slot.set((state, payload));
                        return payload;
                    }
                    6 => panic!("reentrant init"),
                    _ => panic!("invalid fold request {state}"),
                }
            }
        }
