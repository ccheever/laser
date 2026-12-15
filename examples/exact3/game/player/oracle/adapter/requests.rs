    fn start_bank(&mut self, plain:bool)->u32 {
        let request=k::ply_bank(plain,self.seed.is_some(),false).unwrap();
        let result=match request {
            2=>Audio::decode_plain(&self.input),
            _=>Audio::decode(&self.input),
        };
        self.mixer=Some(match k::ply_bank(plain,self.seed.is_some(),result.is_err()).unwrap() {
            4=>return self.refuse(result.err().unwrap()),
            2=>Mixer::plain(self.rate,&result.unwrap()),
            #[cfg(debug_assertions)]
            3=>Mixer::seeded(self.rate,&result.unwrap(),self.seed.unwrap()),
            _=>Mixer::new(self.rate,&result.unwrap()),
        });
        0
    }
    pub fn reserve(&mut self,commands:usize,block:usize) {
        let size=k::ply_storage(self.rate,self.hz,commands as u64,block as u64).unwrap();
        assert_ne!(size.ticks,0,"player reservation exceeds the K slice limit");
        self.batch.commands.reserve(commands);
        self.rows.reserve(size.rows as usize);
        if let Some(mixer)=&mut self.mixer {
            mixer.make_room(commands,size.ticks as usize,size.frames as usize,&mut self.out);
        }
        self.fifo.reserve(size.fifo as usize);
        self.output.reserve(size.block as usize);
    }
    pub fn queued(&self)->usize {self.mixer.as_ref().map_or(0,Mixer::queued)}
    pub fn push(&mut self,arrived:u64)->u32 {
        let request=|phase,ready,refused,first,history|
            k::ply_batch(phase,ready,refused,cfg!(exact_sound_seed="drop-batch"),first,arrived,history).unwrap();
        if request(0,self.mixer.is_some(),self.refused.is_some(),0,false)==6 {return 1;}
        let decoded=exact_game_audio::decode_buffered(&self.input,&mut self.batch,&mut self.rows);
        match request(1,true,decoded.is_err(),self.batch.first,false){
            7=>return self.refuse(batch_refused(&decoded.unwrap_err())),
            5=>return 0,
            _=>{}
        }
        let pushed=self.mixer.as_mut().unwrap().push(&self.batch);
        let head=self.batch.commands.first();
        let code=request(2,true,pushed.is_err(),self.batch.first,head.is_some_and(|h|h.kind==AudioKind::History));
        if code==8 {return self.refuse(pushed.unwrap_err());}
        let restart=self.fault(Fault::FirstBatchRestarts);
        let keep=self.fault(Fault::LedgerKeepsHistory);
        self.clock=k::ply_player_push(&self.clock,&mut self.counts,arrived,self.batch.history,
            head.map_or(0,|c|c.at.0),code==4,restart,keep).unwrap();
        if self.clock.clear!=0 {self.ledger.clear();}
        0
    }
