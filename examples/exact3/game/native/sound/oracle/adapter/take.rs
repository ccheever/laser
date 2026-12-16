        self.hz=sim.world().hz();
        let mut turn=k::NsTurn::default();
        let mut notes=[None,None,None,None];
        let mut input=Some(unread);
        let mut flag=false;
        let mut tick=0;
        let mut late=false;
        loop {
            let op=k::ns_advance(&mut turn,&mut self.state,flag,tick,late).unwrap();
            flag=false;
            match op {
                1=>{notes[1]=self.told();flag=notes[1].is_some();}
                2=>flag=self.suspended.load(Relaxed),
                3=>self.open(),
                4=>{notes[2]=self.told();flag=notes[2].is_some();}
                5=>{
                    self.sound.take(sim,input.take().unwrap());
                    tick=sim.tick().0;
                    late=self.is(Seed::Late);
                }
                6=>self.hand(turn.end_tick,sim.is_paused()),
                7=>{notes[3]=self.silenced();flag=notes[3].is_some();}
                8=>return notes[turn.note as usize].take(),
                _=>unreachable!()
            }
        }
