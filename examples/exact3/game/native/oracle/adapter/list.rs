        let mut entries = None;
        let mut current = None;
        let mut decoded = None;
        let mut names: Vec<String> = vec![];
        let (mut op, mut reply) = (0, 0);
        loop {
            op = gn::gn_list(op, reply).unwrap();
            let effect: io::Result<u32> = match op {
                1 => fs::read_dir(&self.dir).map(|dir| { entries = Some(dir); 0 }),
                2 => match entries.as_mut().unwrap().next() {
                    None => Ok(4),
                    Some(entry) => entry.map(|e| { current = Some(e); 0 }),
                },
                3 => current.as_ref().unwrap().file_type().map(|t| if t.is_file() {0} else {4}),
                4 => {
                    decoded = logical_name(&current.as_ref().unwrap().file_name());
                    Ok(if decoded.is_some() {0} else {4})
                }
                5 => { names.push(decoded.take().unwrap()); Ok(0) }
                6 => {
                    let mut s = [0u32; 6];
                    let mut step = 0;
                    loop {
                        let [_,_,_,_,a,b] = s;
                        let (x,y): (&[u8], &[u8]) = match step {
                            1 | 2 => (names[a as usize].as_bytes(), names[b as usize].as_bytes()),
                            _ => (&[], &[]),
                        };
                        step = gn::gn_store_order(step,u32::try_from(names.len()).map_err(|_|Refusal::Unavailable)?,x,y,&mut s).unwrap();
                        match step {
                            0 => break,
                            1 | 2 => (),
                            3 | 4 => names.swap(s[4] as usize, s[5] as usize),
                            _ => unreachable!(),
                        }
                    }
                    Ok(0)
                }
                100 => return Ok(names),
                _ => return Err(gn_failure(op,0)),
            };
            reply = effect.unwrap_or_else(|e| gn::gn_os_error(e.raw_os_error().unwrap_or_default()).unwrap());
        }
