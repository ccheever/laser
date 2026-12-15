lib=(base/'src/lib.rs').read_text()
lib=lib.replace('use exact_game_core::data::Hasher;', 'use laser_k as k;')
lib=lib.replace('    delay: u64,','    clock: k::PlyClock,\n    mix: k::PlyMix,\n    gain: k::PlyGain,')
lib=re.sub(r'^    (head|arrived|next|level|slope|target|remaining|fade_in|digest|history|skip): .*?,\n','',lib,flags=re.M)
lib=replace(lib,'fn stretch(', '    k::ply_stretch(rate).unwrap()')
lib=replace(lib,'pub fn new(','''        Self {
            rate, hz, held,
            clock: k::ply_player_new(rate,hz,delay).unwrap(),
            mix: k::ply_mix_new().unwrap(),
            gain: k::PlyGain{target:1.0,..Default::default()},
            ledger: Ledger::new(),
            ..Default::default()
        }''')
lib=lib.replace('self.digest.finish()', 'k::gd_finish(&self.mix.digest,1,3).unwrap()').replace('self.next, self.arrived, beyond','self.clock.next, self.clock.arrived, beyond')
lib=lib[:lib.index('        let again =')]+'''        let restart=self.fault(Fault::FirstBatchRestarts);
        let keep=self.fault(Fault::LedgerKeepsHistory);
        self.clock=k::ply_player_push(&self.clock,&mut self.counts,arrived,history,
            head.map_or(0,|c|c.at.0),head.is_some(),restart,keep).unwrap();
        if self.clock.clear!=0 {self.ledger.clear();}
        0
    }

'''+lib[lib.index('    pub fn set_master_volume'):]
lib=lib[:lib.index('    fn set_volume')]+'''
    fn set_volume(&mut self,level:u16,stopped:bool) {
        self.gain=k::ply_set_volume(self.gain,self.rate,level.into(),
            stopped || self.mix.level==0.0 || self.counts[0]==0).unwrap();
    }
    pub fn render(&mut self,frames:usize) {
        self.mix(frames);
        self.gain=k::ply_apply(self.gain,&mut self.output,false).unwrap();
    }
    fn mix(&mut self,frames:usize) {
        self.output.resize(frames*2,0.0);
        self.clock.credit=SKIP;
        self.mix.frame=0;
        let mut resumed=false;
        while (self.mix.frame as usize)<frames {
            self.mix=k::ply_mix(&self.mix,&self.fifo,&mut self.output,&mut self.counts,
                self.rate,self.paused!=0 || self.refused.is_some(),resumed).unwrap();
            if (self.mix.frame as usize)<frames {
                self.fifo.drain(..self.mix.head as usize);
                self.mix.head=0;
                self.produce();
                resumed=true;
            }
        }
    }
    pub fn render_interleaved(&mut self,frames:usize,dst:&mut Vec<f32>) {
        self.render(frames);
        self.interleave(frames,dst);
    }
    fn interleave(&self,frames:usize,dst:&mut Vec<f32>) {
        dst.resize(frames*2,0.0);
        k::ply_interleave(&self.output,dst).unwrap();
    }
    fn produce(&mut self) {
        if self.mixer.is_none() || self.counts[13]!=0 {return;}
        let whole=self.fault(Fault::SkipWhole);
        let cuts=self.fault(Fault::SkipCuts);
        loop {
            self.clock=k::ply_produce(&self.clock,&mut self.counts,&mut self.leads,
                self.held || cfg!(exact_sound_seed="wait"),whole,cuts).unwrap();
            let c=self.clock;
            match c.action {
                0=>return,
                1|2=>{
                    if !self.tick(c.next+c.amount,c.action==1) || c.action==1 {return;}
                }
                3|4=>{
                    let delta=if c.action==3 {c.amount as i64} else {-(c.amount as i64)};
                    if !self.hold(delta) {return;}
                }
                5=>{k::ply_ramp(&mut self.fifo,c.amount,false).unwrap();}
                _=>unreachable!()
            }
        }
    }
'''+lib[lib.index('    fn hold('):]
lib=lib.replace('Tick(self.next)','Tick(self.clock.next)').replace('        self.add(Count::Ticks, to - self.next);\n        self.next = to;','')
lib=lib[:lib.index('        self.add(Count::Starts')]+'''        let from=self.fifo.len();
        self.fifo.extend_from_slice(&self.out.samples[..samples]);
        k::ply_ramp(&mut self.fifo[from..],self.clock.fade,true).unwrap();
        self.clock=k::ply_tick(&self.clock,&mut self.counts,starts,drops as u64,late as u64,repeated as u64).unwrap();
        true
    }
}
'''
(target/'src/lib.rs').write_text(lib)
handoff=(base/'src/handoff.rs').read_text()
handoff=handoff[:handoff.index('        for frame in out_clamped')]+'''        player.gain=laser_k::ply_apply(player.gain,out_clamped,true).unwrap();
'''+handoff[handoff.index('        self.music_head += needed;'):]
(target/'src/handoff.rs').write_text(handoff)
handoff=handoff.replace('    capacity: usize,','    state: laser_k::PlyRing,').replace('    dropped: u64,','')
handoff=replace(handoff,'fn new(capacity:', '''        let state=laser_k::ply_queue(capacity as u64).unwrap();
        Self(Arc::new(Mutex::new(QueueState{state,packets:VecDeque::with_capacity(state.capacity as usize)})))''')
handoff=replace(handoff,'fn try_push(','''        let mut queue=self.0.lock().unwrap_or_else(|e|e.into_inner());
        queue.state=laser_k::ply_admit(&queue.state,bytes.len() as u64,0).unwrap();
        status(queue.state.status,bytes.len())?;
        queue.packets.push_back(BatchPacket{arrived,bytes:bytes.to_vec()});
        Ok(())''')
handoff=handoff.replace('state.packets.drain','state.state=laser_k::ply_clear(&state.state).unwrap();\n            state.packets.drain').replace(').dropped',').state.dropped')
handoff+='''
pub(crate) fn status(tag:u32,bytes:usize)->Result<(),HandoffError>{
    match tag {
        0=>Ok(()),1=>Err(HandoffError::Empty),
        2=>Err(HandoffError::Oversized{bytes,max:MAX_BATCH_BYTES}),
        3=>Err(HandoffError::Full),_=>unreachable!()
    }
}
'''
handoff=handoff[:handoff.index('        let clipped =')]+'''        out_clamped.resize(needed,0.0);
        let clipped=laser_k::game_music_mix(&self.scratch_sfx,music_slice,out_clamped,self.music_bus_gain,self.master_gain).unwrap() as u64;
        player.gain=laser_k::ply_apply(player.gain,out_clamped,true).unwrap();
        self.music_head+=needed;
        let trim=laser_k::ply_music_trim(self.music_head.try_into().unwrap(),self.music_fifo.len().try_into().unwrap()).unwrap();
        if trim!=0 {self.music_fifo.drain(..trim as usize);self.music_head=0;}
'''+handoff[handoff.index('        clipped\n'):]
(target/'src/handoff.rs').write_text(handoff)
output=(base/'src/output.rs').read_text()
output=output[:output.index('struct RingSlot')]+Path('oracle/adapter/ring.rs').read_text()+'\n'+output[output.index('#[derive(Clone)]\npub struct AudioBatchSender'):]
output=output.replace('e.into_inner()).len','e.into_inner()).state.count as usize').replace('e.into_inner()).dropped','e.into_inner()).state.dropped')
output=replace(output,'fn pack_stream_state(', '    laser_k::ply_stream(generation,sample_rate_hz).unwrap()')
output=output.replace('slot.generation.wrapping_add(1).max(1)','(laser_k::ply_configure(slot.generation,sample_rate_hz).unwrap()>>32) as u32')
output=output.replace('(total_frames - offset).min(MAX_REALTIME_CHUNK)','laser_k::ply_chunk((total_frames-offset) as u64).unwrap() as usize')
output=output.replace('if stopped { level | STOPPED } else { level }','laser_k::ply_volume(level.into(),stopped).unwrap() as u16')
output=output.replace('active == 0 || sample_rate_hz != active','laser_k::ply_render(total_frames as u64,active,sample_rate_hz,false).unwrap()==2')
output=replace(output,'for i in 0..left.len()', '                laser_k::ply_stereo(left,right,dst).unwrap();').replace('for i in 0..left.len() {','{')
(target/'src/output.rs').write_text(output)
