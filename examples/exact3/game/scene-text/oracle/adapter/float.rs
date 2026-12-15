        let mut bits=[0];
        let status=st_k::st_float(word.as_bytes(),neg,k==9,self.near.has(Seed::F32ThroughF64),
            &mut vec![0;word.len()+1],&mut bits).unwrap();
        let bits=bits[0];
        match status{
            0=>{},
            1=>return self.kind_fault(v,path,"a decimal".into()),
            2=>return refuse(self,"is not a finite number"),
            3=>return refuse(self,"is not a decimal; a float is written in decimal"),
            4=>{
                let ty=if k==9{"f32"}else{"f64"};
                return refuse(self,&format!("rounds to infinity in `{ty}`"));
            }
            _=>unreachable!()
        }
