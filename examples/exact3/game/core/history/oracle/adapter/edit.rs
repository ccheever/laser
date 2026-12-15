        self.changing("`edit`", |sim| {
            let mut effect = Some(edit);
            let mut result = None;
            let mut phase = 0;
            loop {
                phase = k::gc_history_effect(2, phase, false, true).unwrap();
                match phase {
                    5 => sim.world.scratch.begin(),
                    12 => result = Some((effect.take().unwrap())(&mut sim.world)),
                    13 => {
                        sim.edit_serial += 1;
                        sim.view_edits = sim.edit_serial;
                    }
                    9 => sim.propagate(),
                    11 => sim.world.boundary(),
                    15 => break,
                    _ => panic!("edit interrupted"),
                }
            }
            sim.noted(false);
            result.unwrap()
        })
    }

    pub fn rebuild_derived(&mut self) {
        let mut phase = 0;
        loop {
            phase = k::gc_history_effect(3, phase, false, true).unwrap();
            match phase {
                5 => self.changing("`rebuild_derived`", |sim| sim.world.scratch.begin()),
                14 => self.changing("`rebuild_derived`", |sim| sim.rebuild_rows()),
                11 => self.changing("`rebuild_derived`", |sim| sim.world.boundary()),
                15 => break,
                _ => panic!("rebuild interrupted"),
            }
        }
    }

    pub(crate) fn rebuild(&mut self) {
        self.changing("`rebuild_derived`", |sim| {
            sim.world.scratch.begin();
            sim.rebuild_rows();
        })
    }

    fn rebuild_rows(&mut self) {
        let schema = self.world.schema.clone();
        for (slot, entry) in schema.columns.iter().enumerate() {
            if let Some(rebuild) = entry.rebuild {
                self.world.store.clear(slot);
                rebuild(&mut self.world, Cleared::new());
            }
        }
        self.world.posed = self.world.store.revision();
    }

