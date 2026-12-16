        use crate::{Fault, Marked};
        let world = self.world;
        let columns = &world.schema.columns;
        let resources = &world.schema.resources;
        let skip = world.store.work().fault(Fault::AwakeSkipsMarks);
        let step = |state: &mut [u64], event, index, gen| {
            crate::gc::gc_engine_activity_step(
                columns.len().try_into().unwrap(), resources.len().try_into().unwrap(),
                skip, event, index, gen, state,
            ).unwrap()
        };
        let mut state = [0; 12];
        let mut output = Vec::new();
        let mut request = step(&mut state, 0, 0, 0);
        loop {
            let slot = state[0] as usize;
            request = match request {
                0 => return output,
                1 => {
                    for (index, _) in world.store.schema_windows(slot, schema_probe, since.0) {
                        let entity = world.store.at(index);
                        let (event, gen) = entity.map_or((1, 0), |e| (2, e.generation));
                        assert_eq!(step(&mut state, event, index, gen), 1);
                    }
                    step(&mut state, 3, 0, 0)
                }
                2 => {
                    let marked = world.resources.marked(slot - columns.len(), since);
                    step(&mut state, 3 + u32::from(marked), 0, 0)
                }
                3 => {
                    let name = columns.get(slot).map(|c| c.name)
                        .unwrap_or_else(|| resources[slot - columns.len()].name);
                    let entities = state[4..4 + state[2] as usize].iter().map(|&word| Entity {
                        index: word as u32, generation: (word >> 32) as u32,
                    }).collect();
                    output.push(Marked { name, rows: state[1] as usize, entities });
                    step(&mut state, 5, 0, 0)
                }
                _ => panic!("invalid activity request"),
            };
        }
