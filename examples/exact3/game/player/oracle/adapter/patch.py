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
        let samples=k::ply_sample_count(frames as u64,0).unwrap();
        assert_ne!(samples,u32::MAX,"player output exceeds the K slice limit");
        self.output.resize(samples as usize,0.0);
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
                self.held || cfg!(exact_sound_seed="wait"),whole,cuts,cfg!(exact_sound_seed="fast")).unwrap();
            let c=self.clock;
            match c.action {
                0=>return,
                1|2=>{
                    if !self.tick(c.next+c.amount,c.action==1) || c.action==1 {return;}
                }
                6=>{
                    let from=self.fifo.len();
                    if self.tick(c.next+c.amount,true) {
                        let kept=k::ply_fast(&mut self.fifo[from..],c.amount).unwrap();
                        self.fifo.truncate(from+kept as usize);
                    }
                    return;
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
handoff=(base/'src/handoff.rs').read_text()
handoff=handoff.replace('use std::collections::VecDeque;','')
handoff=handoff[:handoff.index('struct QueueState')]
for module in ['batch','music']:
    handoff+=Path('oracle/adapter',module+'.rs').read_text()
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
lib=replace(lib,'pub fn all(','''        let mut all=[0;34];
        k::ply_all(&self.counts,&self.leads,&mut all,&self.clock,&self.mix,self.ledger.beyond()).unwrap();
        all''')
lib=lib.replace('self.add(Count::Refusals, 1);','let write=k::ply_refuse(&mut self.counts,self.refused.is_some()).unwrap();').replace('if self.refused.is_none() {','if write {')
lib=lib.replace('let tick = u64::from(self.rate).div_ceil(u64::from(self.hz.max(1))) as usize;', '').replace('let frames = ticks * tick;', 'let frames=k::ply_reserve(self.rate,self.hz).unwrap() as usize;')
lib=lib.replace('(level <= 1000)','(k::ply_volume(level as u32,false).unwrap()<=1000)')
lib=lib[:lib.index('        let count = if frames > 0')]+'''        match shifted {
            Ok(())=>k::ply_held(&mut self.counts,frames).unwrap(),
            Err(why)=>self.refuse(why)==0,
        }
    }
'''+lib[lib.index('    fn tick(&mut self,'):]
lib=lib.replace('s.from == s.onset && s.onset >= out.first','k::ply_started(true,out.first,s.from,s.onset).unwrap()')
lib=lib[:lib.index('    fn add(&mut self')]+lib[lib.index('    fn refuse(&mut self'):]
(target/'src/lib.rs').write_text(lib)
output=replace(output,'fn render_chunks_realtime(',Path('oracle/adapter/callback.rs').read_text())
output=output.replace('if self.generation() != expected_generation {','if !laser_k::ply_generation(self.generation(),expected_generation).unwrap() {')
output=output.replace('if !(MIN_AUDIO_SAMPLE_RATE..=MAX_AUDIO_SAMPLE_RATE).contains(&sample_rate_hz) {','if laser_k::ply_configure(0,sample_rate_hz).unwrap()==0 {')
for dst,src in [('left','l'),('right','r')]:
    output=output.replace(f'{dst}[offset..offset + {src}.len()].copy_from_slice({src});', f'laser_k::ply_channel({dst},{src},offset.try_into().unwrap()).unwrap();')
for dst,n in [('left','frames'),('right','frames'),('out','frames * 2')]:
    output=output.replace(f'{dst}[{n}..].fill(0.0);', f'laser_k::ply_silence_tail({dst},({n}).try_into().unwrap()).unwrap();')
    output=output.replace(f'{dst}.fill(0.0);', f'laser_k::ply_silence_tail({dst},0).unwrap();')
(target/'src/output.rs').write_text(output)
# The generic audio adapter allocates a command scratch vector per decode.
# Lend it a player-owned buffer instead, with exactly the same wire traversal.
wire_path=game/'audio/src/wire.rs'
wire=wire_path.read_text()
read=wire[wire.index('fn read(bytes:'):wire.index('#[cfg(test)]\nfn track')]
borrow=read.replace('fn read(bytes:', 'pub fn decode_buffered(bytes:').replace('seed: u32)', 'scratch: &mut Vec<u64>)')
allocation=borrow[borrow.index('let mut w = vec!['):borrow.index('    let r = k::ga_wire(')]
assert 'ga_wire_room' in allocation and allocation.count(';')==2
borrow=borrow.replace(allocation,'''let seed=0;
    let words=k::ply_decode_words(bytes).unwrap() as usize;
    scratch.clear();
    scratch.resize(words,0);
    let mut w=scratch.as_mut_slice();
''')
assert 'scratch.resize(words,0)' in borrow
wire_path.write_text(wire+'\n'+borrow)
path=game/'audio/src/lib.rs'
path.write_text(path.read_text()+'\npub use wire::decode_buffered;\n')
lib=lib.replace('    clock: k::PlyClock,','    rows:Vec<u64>,\n    clock: k::PlyClock,')
lib=lib.replace('self.batch.commands.reserve(commands);','self.batch.commands.reserve(commands); self.rows.reserve(commands*32);')
lib=lib.replace('decode_into(&self.input, &mut self.batch)','exact_game_audio::decode_buffered(&self.input, &mut self.batch,&mut self.rows)')
(target/'src/lib.rs').write_text(lib)
lib=replace(lib,'pub fn open(', '        self.start_bank(false)')
lib=replace(lib,'pub fn open_plain(', '        self.start_bank(true)')
lib=lib[:lib.index('    pub fn reserve(')]+Path('oracle/adapter/requests.rs').read_text()+lib[lib.index('    pub fn set_master_volume'):]
a=lib.index('        let (out, ledger)')
lib=lib[:a]+Path('oracle/adapter/ledger.rs').read_text()+lib[lib.index('        let from=self.fifo.len();',a):]
lib=lib.replace('k::PlyGain{target:1.0,..Default::default()}','k::ply_gain_new().unwrap()')
lib=lib.replace('stopped || self.mix.level==0.0 || self.counts[0]==0','k::ply_stopped(stopped,self.mix.level,self.counts[0]).unwrap()')
lib=lib.replace('self.clock.credit=SKIP;', 'self.clock=k::ply_begin(&self.clock).unwrap();')
lib=lib.replace('self.mix.frame=0;', 'self.mix=k::ply_mix_begin(&self.mix,false).unwrap();')
lib=lib.replace('self.mix.head=0;', 'self.mix=k::ply_mix_begin(&self.mix,true).unwrap();')
lib=lib.replace('self.mixer.is_none() || self.counts[13]!=0','!k::ply_ready(self.mixer.is_some(),self.counts[13]).unwrap()')
(target/'src/lib.rs').write_text(lib)
output=output[:output.index('/// Pre-allocated byte capacity')]+output[output.index('/// Active output stream'):]
output=output[:output.index('#[inline]\nfn pack_stream_state')]+output[output.index('#[inline]\nfn unpack_stream_state'):]
output=replace(output,'fn unpack_stream_state(','''    let pair=laser_k::ply_unpack(bits).unwrap();
    AudioStreamState{generation:pair.first,sample_rate_hz:pair.second}''')
output=replace(output,'fn set_pause_bit(','''        let op=laser_k::ply_pause(bit,paused).unwrap();
        match op.first {
            1=>self.pause_bits.fetch_or(op.second,Ordering::AcqRel),
            _=>self.pause_bits.fetch_and(op.second,Ordering::AcqRel),
        };''')
output=output.replace('self.len() == 0','laser_k::ply_empty(u32::try_from(self.len()).expect("K queue count exceeds u32")).unwrap()')
output=output.replace('value & !STOPPED, value & STOPPED != 0','pair.first as u16,pair.second!=0').replace('player.set_volume(pair.', 'let pair=laser_k::ply_unmute(value.into()).unwrap();\n        player.set_volume(pair.')
output=output.replace('if hz == 0 {','if laser_k::ply_node(hz,false).unwrap()==1 {')
output=output.replace('Audio::decode(&bank_bytes)\n            .map_err(|why| Refusal(format!("invalid audio sound bank: {why}")))?;', '''let result=Audio::decode(&bank_bytes);
        if laser_k::ply_node(hz,result.is_err()).unwrap()==2 {
            let why=result.err().unwrap();
            return Err(Refusal(format!("invalid audio sound bank: {why}")));
        }''')
output=replace(output,'fn configure(',Path('oracle/adapter/configure.rs').read_text())
output=output[:output.index('    fn render_interleaved_realtime(')]+Path('oracle/adapter/destinations.rs').read_text()
(target/'src/output.rs').write_text(output)
