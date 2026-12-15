    let mode=arguments.first().and_then(|s|s.to_str()).unwrap_or("");
    let mut state=[0;3];
    let mut make=Some(made);
    let mut bytes=Vec::new();
    let mut hashes=Vec::<crate::DriveHash>::new();
    let mut pins=String::new();
    let mut error=None::<String>;
    loop {
        let cmd=scenario_k::sc_cli(&mut state,arguments.len().try_into().unwrap(),mode.as_bytes(),
            error.is_none(),hashes.len().try_into().unwrap()).unwrap();
        let result:Result<(),String>=match cmd {
            1=>make.take().unwrap()().drive().map(|d| bytes=d.encode()),
            2=>std::fs::write(&arguments[1],&bytes).map_err(|e|e.to_string()),
            3=>std::fs::read(&arguments[1]).map(|b|bytes=b).map_err(|e|e.to_string()),
            4=>drive_history::<G>(&bytes,History::ALL[state[1] as usize]).map(|v|hashes=v),
            5=>{
                let h=&hashes[state[2] as usize];
                let mut buf=[0;64];
                let n=scenario_k::sc_print_pin(&mut buf,h.tick.0,h.world,h.emitted).unwrap();
                pins.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
                Ok(())
            }
            6=>return Ok(pins),
            7..=10=>{
                let path=arguments.get(1).map(|s|format!("{s:?}")).unwrap_or_default();
                let detail=error.unwrap_or_default();
                let mut dst=vec![0;path.len()+detail.len()+96];
                let n=scenario_k::sc_cli_message(cmd,path.as_bytes(),detail.as_bytes(),&mut dst).unwrap();
                dst.truncate(n as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            _=>unreachable!()
        };
        error=result.err();
    }
