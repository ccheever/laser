        let mut limbs=[0;4];
        let status=st_k::st_ticks(number.as_bytes(),self.desc.hz(),
            match unit {"t"=>0,"s"=>1,"ms"=>2,_=>unreachable!()},
            self.near.has(Seed::DurationProduct),&mut limbs).unwrap();
        let ticks=limbs.into_iter().rev().fold(0u128,|n,d|(n<<32)+d as u128);
        let past=||{
            let sign=if neg{"-"}else{""};
            Err(NoValue::Range(format!("`{sign}{number}{unit}` is a tick count that does not fit the field")))
        };
        match status {
            0=>return Ok(ticks),
            1=>{},
            2=>return past(),
            3=>{
                let message=format!("`{number}t` is not a whole number of ticks");
                let fault=Fault::new("K-int-float",message,"write a whole tick count".into());
                self.fail(v.at,path,fault.expected("a whole number of ticks"));
                return Err(NoValue::Refused);
            },
            _=>panic!("bad duration status {status}"),
        }
