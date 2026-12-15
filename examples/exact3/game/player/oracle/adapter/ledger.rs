        let out=&self.out;
        let mut row=k::PlyLedger::default();
        let mut key=None;
        loop {
            let (one_shot,from,onset)=match row.action {
                1=>{
                    let s=&out.sounds[row.index as usize];
                    key=match s.key {SoundKey::OneShot(x)=>Some(x),_=>None};
                    (key.is_some(),s.from,s.onset)
                }
                2=>{
                    key=match out.dropped[row.index as usize] {SoundKey::OneShot(x)=>Some(x),_=>None};
                    (key.is_some(),0,0)
                }
                3|4=>{self.ledger.push(key.take().unwrap());(false,0,0)}
                _=>(false,0,0)
            };
            row=k::ply_ledger(&row,u32::try_from(out.sounds.len()).expect("K sounds count exceeds u32"),u32::try_from(out.dropped.len()).expect("K dropped count exceeds u32"),
                u32::try_from(out.samples.len()).expect("K samples count exceeds u32"),heard,one_shot,out.first,from,onset).unwrap();
            if row.action==0 {break;}
        }
        let starts=row.starts;
        let samples=row.samples as usize;
        let (late,repeated,drops)=(out.late.len(),out.repeated,out.dropped.len());
