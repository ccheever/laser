    let mut state = [0u32;3];
    let pins: Vec<_> = drive.pins.iter().map(|p|p.tick.0).collect();
    let cursors=drive.pins.iter().map(|p|p.input_cursor).collect::<Vec<_>>();
    let inputs: Vec<_> = drive.inputs.iter().map(|p| p.enqueue.0).collect();
    let mut hashes = Vec::new();
    loop {
        let command = scenario_k::sc_drive_rows(&mut state, &pins, &cursors, false, &inputs, sim.tick().0,
                                           sim.is_paused(), load.is_some()).unwrap();
        match command {
            0 => return Ok(hashes),
            1 => {
                let tick = sim.tick().0;
                sim = load.unwrap()(&sim.save()).map_err(|e|
                    sc_drive_message(5,tick,&e.to_string(),""))?;
            }
            2 => sim.input(drive.inputs[state[1] as usize].event.clone()).map_err(|e| e.to_string())?,
            3 => { sim.step(1); }
            4 => hashes.push(DriveHash {tick:drive.pins[state[2] as usize-1].tick,
                                        world:sim.hash(),emitted:sim.emitted_digest()}),
            10..=14|16=>return Err(sc_drive_message(command,if command==13{inputs[state[1] as usize]}else{sim.tick().0},"","")),
            _ => unreachable!("bad continuation"),
        }
    }
