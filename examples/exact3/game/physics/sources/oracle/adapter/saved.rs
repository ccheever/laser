        let mut state=[0;3];
        let mut receipt=0;
        let mut ok=true;
        loop {
            let s=entries.get(state[0] as usize);
            let owner=s.map(|s|s.binding.collider);
            match k::ps_saved_step(entries.len() as u64,owner.map_or(0,entity),receipt,ok,&mut state).unwrap(){
                0=>return Err(DecodeError::Invalid{at,what:"invalid saved obstacle index"}),
                1=>receipt=entity(s.unwrap().receipt.owner()),
                2=>ok=s.unwrap().motion.check(owner.unwrap()).is_ok(),
                3=>ok=s.unwrap().slots.valid(owner.unwrap()),
                4=>break,
                5=>continue,
                _=>unreachable!()
            }
        }
