                let scratch = &self.world.scratch;
                let mut keys = vec![0; scratch.slots.len()];
                let report = crate::gc::gc_sim_prove_scratch(
                    &scratch.meta, tick.0, kept, loaded, opened, &mut keys,
                ).unwrap();
                if report.failed {
                    return Err(ScratchMismatch {
                        tick: Tick(report.tick),
                        types: keys[..report.count as usize].iter()
                            .map(|&key| scratch.slots[key as usize].name)
                            .collect(),
                    });
                }
