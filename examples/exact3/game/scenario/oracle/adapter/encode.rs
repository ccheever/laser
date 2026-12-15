        let mut inputs=Vec::new();
        for row in &self.inputs {
            let event=data::encode(&row.event);
            inputs.extend(u32::try_from(event.len()).unwrap().to_le_bytes());
            inputs.extend(row.enqueue.0.to_le_bytes());
            inputs.extend(event);
        }
        let pins=self.pins.iter().flat_map(|p|[p.tick.0,p.input_cursor]).collect::<Vec<_>>();
        let encode=|dst:&mut [u8]|scenario_k::sc_encode(&self.arguments,self.seed,self.identity.logic,
            self.identity.content,&inputs,&pins,dst).unwrap();
        let size=encode(&mut []);
        assert_ne!(size,u32::MAX);
        let mut bytes=vec![0;size as usize];
        assert_eq!(encode(&mut bytes),size);
        bytes
