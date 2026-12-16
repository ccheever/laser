def edit(text, old, new):
    count = text.count(old)
    assert count == 1, (old, count)
    return text.replace(old, new)

lib=(base/'src/lib.rs').read_text()
lib=edit(lib,'use exact_game_core::data::Hasher;', 'use laser_k as k;')
lib=edit(lib,'    delay: u64,','    clock: k::PlyClock,\n    mix: k::PlyMix,\n    gain: k::PlyGain,')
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
                let kept=k::ply_compact(&mut self.fifo,self.mix.head).unwrap() as usize;
                assert!(kept<=self.fifo.len());
                self.fifo.truncate(kept);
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
lib=edit(lib,'Tick(self.next)','Tick(self.clock.next)')
lib=edit(lib,'        self.add(Count::Ticks, to - self.next);\n        self.next = to;','')
lib=lib[:lib.index('        self.add(Count::Starts')]+'''        let from=self.fifo.len();
        self.fifo.resize(from+samples,0.0);
        self.clock=k::ply_feed(&self.clock,&self.out.samples[..samples],&mut self.fifo[from..],
            &mut self.counts,starts,drops as u64,late as u64,repeated as u64).unwrap();
        true
    }
}
'''
handoff=(base/'src/handoff.rs').read_text()
handoff=edit(handoff,'use std::collections::VecDeque;','')
handoff=handoff[:handoff.index('struct QueueState')]
for module in ['batch','music']:
    handoff+=Path('oracle/adapter',module+'.rs').read_text()
(target/'src/handoff.rs').write_text(handoff)
output=(base/'src/output.rs').read_text()
output=output[:output.index('struct RingSlot')]+Path('oracle/adapter/ring.rs').read_text()+'\n'+output[output.index('#[derive(Clone)]\npub struct AudioBatchSender'):]
output=edit(output,'e.into_inner()).len','e.into_inner()).state.count as usize')
output=edit(output,'e.into_inner()).dropped','e.into_inner()).state.dropped')
output=edit(output,'if stopped { level | STOPPED } else { level }','laser_k::ply_volume(level.into(),stopped).unwrap() as u16')
lib=replace(lib,'pub fn all(','''        let mut all=[0;34];
        k::ply_all(&self.counts,&self.leads,&mut all,&self.clock,&self.mix,self.ledger.beyond()).unwrap();
        all''')
lib=edit(lib,'self.add(Count::Refusals, 1);','let write=k::ply_refuse(&mut self.counts,self.refused.is_some()).unwrap();')
lib=edit(lib,'if self.refused.is_none() {','if write {')
lib=edit(lib,'(level <= 1000)','(k::ply_volume(level as u32,false).unwrap()<=1000)')
lib=lib[:lib.index('        let count = if frames > 0')]+'''        match shifted {
            Ok(())=>k::ply_held(&mut self.counts,frames).unwrap(),
            Err(why)=>self.refuse(why)==0,
        }
    }
'''+lib[lib.index('    fn tick(&mut self,'):]
lib=lib[:lib.index('    fn add(&mut self')]+lib[lib.index('    fn refuse(&mut self'):]
output=replace(output,'fn render_chunks_realtime(',Path('oracle/adapter/callback.rs').read_text())
output=edit(output,'if self.generation() != expected_generation {','if !laser_k::ply_generation(self.generation(),expected_generation).unwrap() {')
# The generic audio adapter allocates a command scratch vector per decode.
# Lend it a player-owned buffer instead, with exactly the same wire traversal.
wire_path=game/'audio/src/wire.rs'
wire=wire_path.read_text()
read=wire[wire.index('fn read(bytes:'):wire.index('#[cfg(test)]\nfn track')]
borrow=edit(read,'fn read(bytes:', 'pub fn decode_buffered(bytes:')
borrow=edit(borrow,'seed: u32)', 'scratch: &mut Vec<u64>)')
allocation=borrow[borrow.index('let mut w = vec!['):borrow.index('    let r = k::ga_wire(')]
assert 'ga_wire_room' in allocation and allocation.count(';')==2
borrow=edit(borrow,allocation,'''let seed=0;
    let words=k::ply_decode_words(bytes).unwrap() as usize;
    scratch.clear();
    scratch.resize(words,0);
    let mut w=scratch.as_mut_slice();
''')
assert 'scratch.resize(words,0)' in borrow
wire_path.write_text(wire+'\n'+borrow)
path=game/'audio/src/lib.rs'
path.write_text(path.read_text()+'\npub use wire::decode_buffered;\n')
lib=edit(lib,'    clock: k::PlyClock,','    rows:Vec<u64>,\n    clock: k::PlyClock,')
lib=lib[:lib.index('    pub fn reserve(')]+Path('oracle/adapter/requests.rs').read_text()+lib[lib.index('    pub fn set_master_volume'):]
lib=replace(lib,'pub fn open(', '        self.start_bank(false)')
lib=replace(lib,'pub fn open_plain(', '        self.start_bank(true)')
a=lib.index('        let (out, ledger)')
lib=lib[:a]+Path('oracle/adapter/ledger.rs').read_text()+lib[lib.index('        let from=self.fifo.len();',a):]
lib=edit(lib,'k::PlyGain{target:1.0,..Default::default()}','k::ply_gain_new().unwrap()')
lib=edit(lib,'stopped || self.mix.level==0.0 || self.counts[0]==0','k::ply_stopped(stopped,self.mix.level,self.counts[0]).unwrap()')
lib=edit(lib,'self.clock.credit=SKIP;', 'self.clock=k::ply_begin(&self.clock).unwrap();')
lib=edit(lib,'self.mix.frame=0;', 'self.mix=k::ply_mix_begin(&self.mix,false).unwrap();')
lib=edit(lib,'self.mix.head=0;', 'self.mix=k::ply_mix_begin(&self.mix,true).unwrap();')
lib=edit(lib,'self.mixer.is_none() || self.counts[13]!=0','!k::ply_ready(self.mixer.is_some(),self.counts[13]).unwrap()')
output=output[:output.index('/// Pre-allocated byte capacity')]+output[output.index('/// Active output stream'):]
output=output[:output.index('#[inline]\nfn pack_stream_state')]+output[output.index('#[inline]\nfn unpack_stream_state'):]
output=replace(output,'fn unpack_stream_state(','''    let pair=laser_k::ply_unpack(bits).unwrap();
    AudioStreamState{generation:pair.first,sample_rate_hz:pair.second}''')
output=replace(output,'fn set_pause_bit(','''        let op=laser_k::ply_pause(bit,paused).unwrap();
        match op.first {
            1=>self.pause_bits.fetch_or(op.second,Ordering::AcqRel),
            _=>self.pause_bits.fetch_and(op.second,Ordering::AcqRel),
        };''')
output=edit(output,'self.len() == 0','laser_k::ply_empty(u32::try_from(self.len()).expect("K queue count exceeds u32")).unwrap()')
output=edit(output,'value & !STOPPED, value & STOPPED != 0','pair.first as u16,pair.second!=0')
output=edit(output,'player.set_volume(pair.', 'let pair=laser_k::ply_unmute(value.into()).unwrap();\n        player.set_volume(pair.')
output=edit(output,'if hz == 0 {','if laser_k::ply_node(hz,false).unwrap()==1 {')
output=edit(output,'Audio::decode(&bank_bytes)\n            .map_err(|why| Refusal(format!("invalid audio sound bank: {why}")))?;', '''let result=Audio::decode(&bank_bytes);
        if laser_k::ply_node(hz,result.is_err()).unwrap()==2 {
            let why=result.err().unwrap();
            return Err(Refusal(crate::message(2,0,&why.to_string())));
        }''')
output=edit(output,'"audio render node requires positive tick rate".into()', 'crate::message(1,0,"")')
lib=edit(lib,'.ok_or("invalid master volume; fix: choose 0 through 1000")','.ok_or_else(volume_error)')
lib+='\n'+Path('oracle/adapter/messages.rs').read_text()
output=replace(output,'fn configure(',Path('oracle/adapter/configure.rs').read_text())
output=output[:output.index('    fn render_interleaved_realtime(')]+Path('oracle/adapter/destinations.rs').read_text()
(target/'src/output.rs').write_text(output)
(target/'src/lib.rs').write_text(lib)
