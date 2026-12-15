        let mut st=[0u64;3];
        let counts=[self.arguments.len() as u64,self.inputs.len() as u64,self.pins.len() as u64];
        let mut dst=[0;28];
        let mut bytes=Vec::new();
        loop {
            let i=usize::try_from(st[1]).unwrap();
            let event=self.inputs.get(i);
            let pin=self.pins.get(i);
            let values=[self.seed,self.identity.logic,self.identity.content,
                event.map_or(0,|v|v.enqueue.0),pin.map_or(0,|p|p.tick.0),pin.map_or(0,|p|p.input_cursor)];
            let op=scenario_k::sc_emit(&mut st,&counts,&values,&mut dst).unwrap();
            match op {
                0=>return bytes,
                6=>panic!("a length fits in 32 bits: TryFromIntError(())"),
                1..=5=>bytes.extend_from_slice(&dst[..usize::try_from(st[2]).unwrap()]),
                _=>unreachable!("invalid encoder request"),
            }
            match op {
                1=>bytes.extend_from_slice(&self.arguments),
                3=>bytes.extend(data::encode(&event.unwrap().event)),
                _=>{}
            }
        }
