        let mut failed=None;
        for pass in 0..2 {
            let mut actions=[0;4];
            let n=crate::k::aw_save_actions(aside.is_some(),store.is_some(),pass==1,&mut actions).unwrap();
            for &action in &actions[..n as usize] {
                match action {
                    1=>*lock(&self.saved)=Some(bytes.to_vec()),
                    2=>{lock(&self.aside).get_or_insert_with(||bytes.to_vec());}
                    3=>self.refuse(failed.take().or_else(||aside.cloned()).unwrap()),
                    4=>wake(),
                    5=>failed=store.unwrap().keep(bytes).err(),
                    6=>failed=store.unwrap().set_aside(bytes).err(),
                    _=>unreachable!(),
                }
            }
            if failed.is_none() {break;}
        }
