        let has_content = resources.is_some();
        let mut install = resources;
        let mut args = Some(args);
        let mut phase = 0;
        loop {
            phase = k::gc_history_effect(0, phase, has_content, true).unwrap();
            match phase {
                1 => (install.take().unwrap())(&mut sim),
                2 => {
                    sim.args = Rc::new(args.take().unwrap());
                    sim.content_args = sim.args.clone();
                    sim.args_paused = sim.pause_value(&*sim.args);
                    sim.refresh_pause();
                }
                6 => {
                    #[cfg(debug_assertions)]
                    sim.world.resources.count(|w| w.setups += 1);
                    (sim.calls.setup)(&mut sim.world, &*sim.args);
                }
                9 => sim.propagate(),
                11 => sim.world.boundary(),
                15 => return Ok(sim),
                _ => panic!("setup interrupted"),
            }
        }
    }

