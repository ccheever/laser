    pub(super) fn parse_at(file: &str, text: &str, mut count: impl FnMut()) -> Result<Self,String> {
        let mut bytes = vec![0;text.len()];
        let mut progress = [0;4];
        let mut size = text.len()/64+1;
        let (mut rows,mut slots);
        let status = loop {
            rows=vec![0;5*size];
            slots=vec![0;3*size];
            let code=super::abi::lo_replay_parse(text.as_bytes(),usize::BITS<64,&mut bytes,
                &mut rows,&mut slots,&mut progress).unwrap();
            if code!=3 {break code;}
            let next=(size*2).min(u32::MAX as usize/5);
            assert!(next>size);
            size=next;
        };
        let [lines,keys,length,column]=progress;
        for _ in 0..lines {count();}
        if status!=0 {
            let n=lines as usize;
            let message = match status {
                50|51=>{
                    let phase=["seconds","build_seconds"][(status-50) as usize];
                    let seconds=f64::from_bits(rows[(n-1)*5+2+(status-50) as usize]);
                    format!("record finite {phase} from 0 through {MAX_PHASE_SECONDS} seconds, got {seconds}")
                }
                52=>format!("phase totals exceed {MAX_RECORD_SECONDS} seconds and cannot be used for replay growth; check the timing values"),
                _=>{
                    let label=match status {
                        16=>"EOF while parsing a list",
                        17=>"EOF while parsing an object",
                        18=>"EOF while parsing a string",
                        19=>"EOF while parsing a value",
                        20=>"expected `:`",
                        21=>"expected `,` or `]`",
                        22=>"expected `,` or `}`",
                        23=>"expected ident",
                        24=>"expected value",
                        25=>"invalid escape",
                        26=>"invalid number",
                        27=>"number out of range",
                        28=>"invalid unicode code point",
                        29=>"control character (\\u0000-\\u001F) found while parsing a string",
                        30=>"key must be a string",
                        31=>"lone leading surrogate in hex escape",
                        32=>"trailing comma",
                        33=>"trailing characters",
                        34=>"unexpected end of hex escape",
                        35=>"recursion limit exceeded",
                        _=>"invalid timing record",
                    };
                    format!("{label} at line 1 column {column}")
                }
            };
            return Err(format!("{file}:{n}: {message}"));
        }
        bytes.truncate(length as usize);
        rows.truncate(lines as usize*5);
        slots.truncate(keys as usize*3);
        let string=|w:u64|{
            let start=(w>>32) as usize;
            String::from_utf8(bytes[start..start+(w as u32 as usize)].to_vec()).unwrap()
        };
        let readings=rows.chunks_exact(5).map(|r|Timing{
            command:string(r[0]),
            build_prepare:(r[1]!=u64::MAX).then(||string(r[1])),
            seconds:f64::from_bits(r[2]),
            build_seconds:f64::from_bits(r[3]),
            evidence:match r[4] {0=>Evidence::Measured,1=>Evidence::Apportioned,_=>unreachable!()},
        }).collect();
        Ok(Self { bytes, rows, slots, readings })
    }

    pub(super) fn get(&self,(command,prepare):(&str,Option<&str>))->Option<&Timing>{
        let pos=super::abi::lo_replay_lookup(&self.bytes,&self.rows,&self.slots,command.as_bytes(),
            prepare.unwrap_or_default().as_bytes(),prepare.is_some()).unwrap();
        self.readings.get(pos as usize)
    }

    #[cfg(test)]
    pub(super) fn values(&self)->impl Iterator<Item=&Timing>{
        self.slots.chunks_exact(3).map(|slot|&self.readings[slot[0] as usize])
    }
}
