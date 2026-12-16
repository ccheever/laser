    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
        let mut slots=[0u64;22];
        let mut paths=Vec::new();
        let mut targets=Vec::new();
        let mut flag=String::new();
        let bad=|flag:&str| format!("{flag} needs a value it can read; {USAGE}");
        for (i,word) in args.into_iter().enumerate() {
            if slots[0]==17 { targets.resize(word.len(),0); }
            let is_flag=slots[0]==0;
            let status=gn::gn_command_token(word.as_bytes(),u32::try_from(i).map_err(|_|bad(&flag))?,cfg!(debug_assertions),&mut slots,&mut targets).unwrap();
            match status {
                0=>{},
                1=>return Err(format!("{word} is not an option; {USAGE}")),
                2=>return Err(bad(&flag)),
                _=>unreachable!()
            }
            if is_flag {flag=word.clone();}
            paths.push(word);
        }
        match gn::gn_command_finish(&mut slots).unwrap() {
            0=>{},
            2=>return Err(bad(&flag)),
            3=>return Err("--capture-at supplies all ticks; fix: omit --ticks and list distinct ticks in increasing order".into()),
            4=>return Err("--capture-at is for grouped inspection; fix: use --held --hash --screenshot without a window, reload, save, load or frame recording".into()),
            5=>return Err("a script needs a held clock; fix: add --held".into()),
            6=>return Err("--seconds and --offscreen run a live clock; fix: drop them or --held".into()),
            _=>unreachable!()
        }
        let path=|i:usize|slots[i].checked_sub(1).map(|j|PathBuf::from(&paths[j as usize]));
        targets.truncate(usize::try_from(slots[17]).map_err(|_|bad(&flag))?);
        let float=|i:usize|f32::from_bits(u32::try_from(slots[i]).unwrap());
        Ok(Command {
            held:slots[1]!=0,hash:slots[2]!=0,offscreen:slots[3]!=0,window:slots[4]!=0,
            #[cfg(debug_assertions)]
            reload_stdio:slots[5]!=0,
            input:path(6),screenshot:path(7),report:path(8),frames:path(9),save:path(10),load:path(11),
            ticks:slots[12],
            scale:(slots[18]&8192!=0).then(||float(13)),
            seconds:(slots[18]&16384!=0).then(||f64::from_bits(slots[14])),
            size:(slots[18]&32768!=0).then(||[float(15),float(20)]),
            seed:slots[16].checked_sub(1).map(|j|SEEDS[j as usize]),
            #[cfg(debug_assertions)]
            capture_at:targets,
        })
    }
