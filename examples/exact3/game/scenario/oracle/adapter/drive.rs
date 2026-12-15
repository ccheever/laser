    let mut state = [0u32;3];
    let pins: Vec<_> = drive.pins.iter().flat_map(|p| [p.tick.0,p.input_cursor]).collect();
    let inputs: Vec<_> = drive.inputs.iter().map(|p| p.enqueue.0).collect();
    let mut hashes = Vec::new();
    loop {
        let command = scenario_k::sc_drive(&mut state, &pins, &inputs, sim.tick().0,
                                           sim.is_paused(), load.is_some()).unwrap();
        match command {
            0 => return Ok(hashes),
            1 => {
                let tick = sim.tick().0;
                sim = load.unwrap()(&sim.save()).map_err(|e|
                    format!("the save made at tick {tick} did not load back: {e}"))?;
            }
            2 => sim.input(drive.inputs[state[1] as usize].event.clone()).map_err(|e| e.to_string())?,
            3 => { sim.step(1); }
            4 => hashes.push(DriveHash {tick:drive.pins[state[2] as usize-1].tick,
                                        world:sim.hash(),emitted:sim.emitted_digest()}),
            10 => return Err("drive pins must be nonempty and increasing; add ordered ticks".into()),
            11 => return Err("drive inputs must be ordered by enqueue tick; order the script".into()),
            12 => return Err("drive pin input cursor is invalid; encode the scenario again".into()),
            13 => return Err(format!("drive skipped input at tick {}",inputs[state[1] as usize])),
            14 => return Err(format!("drive paused at tick {}; resume it",sim.tick().0)),
            16 => return Err("drive pin precedes one of its inputs; encode the scenario again".into()),
            _ => unreachable!("bad continuation"),
        }
    }
