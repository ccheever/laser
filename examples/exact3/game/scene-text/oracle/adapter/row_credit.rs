                charged = charged.zip(size).and_then(|(a,b)| {
                    let mut n=[a];
                    (st_k::st_bake_charge(b,self.held,false,&mut n).unwrap()==0).then_some(n[0])
                });
            }
            if charged.is_none() { break; }
        }
        match charged {
