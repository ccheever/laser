        let flags:Vec<u8>=controls.iter().map(|c| u8::from(c.press.is_some()) |
            (u8::from(c.input.is_some())<<1) | (u8::from(tapped.contains(&c.id))<<2)).collect();
        let choice=crate::dt_ffi::dt_walk_pick(&mut rng.0,&flags,(steps-added) as u64).unwrap();
        let event=match choice as u32 {
            0=>Event::Clock(interval),
            1=>Event::Clock(60_000.0),
            2=>{
                let c=&controls[(choice>>32) as usize];
                tapped.insert(c.id.clone());
                Event::Tap(c.id.clone())
            }
            3=>{
                let c=&controls[(choice>>32) as usize];
                let visit=visits.entry(c.id.clone()).or_default();
                let value=inputs.draw(&c.id,*visit,&mut rng);
                *visit+=1;
                Event::Type(c.id.clone(),value)
            }
            _=>unreachable!(),
        };
