"""Overlay only the paths implemented in K. Each edit names its exact old boundary."""
def apply(src):
    def region(module,start,end,replacement):
        file=src/(module+'.rs')
        code=file.read_text()
        i=code.index(start)
        j=code.index(end,i+len(start))
        file.write_text(code[:i]+replacement+code[j:])
    region('capsule','        self.tick.encode(&mut w);','        for frame in &self.frames','')
    region('capsule','        let mut h = Hasher::new();','\n    }','''        grbindings::ffi::gr_chain(previous,self.tick.0,w.as_bytes(),
            self.hash.is_some(),self.hash.unwrap_or_default(),
            self.emitted.is_some(),self.emitted.unwrap_or_default()).unwrap()''')
    region('events','    match e.kind {','\n}', '''    let kind = match e.kind {
        InputKind::Arguments(_) => 4,
        InputKind::Message(_) => 5,
        _ => 0,
    };
    grbindings::ffi::gr_category(kind,e.player.0).unwrap() as u16''')
    search=src/'search.rs'
    search.write_text(search.read_text().split('pub(crate) fn search(')[0]+
                      (type(src)('oracle/adapter/search.rs')).read_text())
    region('codec','    if count > 0 && least == 0','    Ok(count)', '''    match grbindings::ffi::gr_count(count as u64,left as u64,least as u64).unwrap(){
        956=>return Err(refusal::nothing_held(count,at)),
        929=>return Err(refusal::count(count,at,left)),
        _=>{}
    }
''')
    region('codec','        let mut w = Writer::new();\n        w.raw(MAGIC);','\n    }','''        let mut w=Writer::new();
        for p in self.parts(){p.write(&mut w);}
        let mut bytes=vec![0;w.as_bytes().len()+23];
        let n=grbindings::ffi::gr_encode(&mut bytes,w.as_bytes()).unwrap();
        assert_eq!(n as usize,bytes.len());
        bytes''')
    region('codec','        let mut chain_seen = true;','            match tag {','''        let mut state=grbindings::ffi::gr_parts().unwrap();
        for p in all {
            state=grbindings::ffi::gr_part(&state,p.tag as u32,p.required,grbindings::width(p.bytes.len())).unwrap();
            match state.code {
                906=>return Err(refusal::header_fact()),
                908=>return Err(refusal::tick_fact()),
                911=>return Err(refusal::unknown_part(p.tag)),
                _=>{}
            }
            let tag=state.action as u16;
''')
    region('codec','                1..=11 | 13 if','                    records.push', '''                1..=11 | 13 => headers[tag as usize]=Some(p.bytes),
                12=>starting_save=Some(p.bytes),
                20=>{
''')
    region('codec','                    chain_seen = false;','                    let r = records.last_mut()', '''                }
                21..=25 | 256..=511=>{
''')
    region('codec','                41 if p.required','        data::shared_sort_by', '''                41=>crashed=true,
                40=>pending=Some(frame_data(&p.bytes,&_options)?.1),
                255|0=>{},
                _=>unreachable!()
            }
        }
''')
    region('codec','                        23 if r.hash.is_none()', '                        256..=511 =>', '''                        23=>r.hash=Some(scalar_read(tag,&p.bytes)?.value),
                        24=>r.emitted=Some(scalar_read(tag,&p.bytes)?.value),
                        25=>r.chain=scalar_read(tag,&p.bytes)?.value,
''')
    region("capsule","use exact_game_data::{Data, Hasher, Writer};","use std::fmt;", "use exact_game_data::{Data,Writer};\nuse grbindings::ffi as k;\n")
    def swap(module,old,new):
        path=src/(module+'.rs')
        data=path.read_text()
        assert data.count(old)==1,old
        path.write_text(data.replace(old,new))
    swap('search','self.ticks_folded += 1;', '''self.ticks_folded=grbindings::ffi::gr_probe(true,false,0,self.ticks_folded).unwrap().folds;''')
    swap('search','if r.hash.is_none() {','''let reply=grbindings::ffi::gr_probe(false,r.hash.is_some(),r.chain,self.ticks_folded).unwrap();
        if reply.code==987 {''')
    swap('search','Ok(r.chain)','Ok(reply.value)')
    swap('recorder','if len > MAX_CAPSULE_BYTES {','if grbindings::ffi::gr_measure(len as u64,MAX_CAPSULE_BYTES as u64,true).unwrap()!=0 {')
    swap('recorder','match len > self.limit &&','match grbindings::ffi::gr_measure(len as u64,self.limit as u64,false).unwrap()!=0 &&')
    swap('recorder','if sim.tick() == start || !(sim.tick().0 - start.0).is_multiple_of(every) {','if !grbindings::ffi::gr_recorder_roll(start.0,sim.tick().0,every).unwrap() {')
    region('recorder','        if state.tick().0.checked_sub','        if fault!(self, DropArguments)', '')
    region('recorder','        let interval = (state.tick()', '        let hash = ||', '''        let spacing=if fault!(self,AlwaysCheckpoint){64}else{self.capsule.header.checkpoint_every};
        let plan=|frames,save|grbindings::ffi::gr_grow(start,tick.0,state.tick().0,self.capsule.header.hash_every,
            spacing,len as u64,frames,save,MAX_CAPSULE_BYTES as u64,fault!(self,DenseTicks),false).unwrap();
        let needs=plan(0,0);
        if needs.code==964 {return Err(refusal::one_tick());}
        let interval=needs.hashed!=0;
''')
    region('recorder','        let kept = interval','        Ok(Growth {','''        let save=(needs.checkpoint!=0).then(||(state.tick(),state.save()));
        let sizes:Vec<_>=r.frames.iter().map(|f|f.bytes().len() as u64).collect();
        let charge=plan(grbindings::ffi::gr_total(&sizes,true).unwrap(),
            save.as_ref().map_or(0,|s|s.1.len() as u64));
        let kept=charge.keep!=0;
        let len=charge.length as usize;
''')
    region('recorder','        if *sim.lifetime() != self.lifetime {\n            return Err(refusal::recorder_history());\n        }\n        if sim.tick()', '        let tick = self.capsule.end_tick();','''        let confirmed=sim.confirmed_through()==sim.tick().0.checked_sub(1).map(Tick);
        match grbindings::ffi::gr_recorder_observe(0,true,*sim.lifetime()==self.lifetime,
            sim.tick().0,self.capsule.end_tick().0,confirmed || fault!(self,RecordUnconfirmed)).unwrap(){
            960=>return Err(refusal::recorder_history()),
            1=>return Ok(()),
            961=>return Err(refusal::observe_unconfirmed()),
            _=>{}
        }
''')
    swap('replay','CHECKPOINT_INTERVAL.div_ceil(h.hash_every) * h.hash_every','grbindings::ffi::gr_spacing(h.hash_every).unwrap()')
    region('replay','        if target < self.capsule.header.start_tick','        Ok(())','''        if grbindings::ffi::gr_replay_request(self.capsule.header.start_tick.0,
            self.capsule.end_tick().0,self.sim.tick().0,target.0,0,true).unwrap()==979 {
            return Err(refusal::outside(target.0));
        }
''')
    swap('replay','if self.halted.is_some() || target < self.sim.tick() {','''if grbindings::ffi::gr_replay_request(self.capsule.header.start_tick.0,self.capsule.end_tick().0,
            self.sim.tick().0,target.0,self.halted.is_some() as u32,true).unwrap()==1 {''')
    swap('replay','if self.sim.tick() == tick {','if grbindings::ffi::gr_replay_step(tick.0,self.sim.tick().0,false,0).unwrap()==993 {')
    region('replay','            if r.hash.is_some_and','                return Err(refusal::hash_differs', '''            if grbindings::ffi::gr_boundary(r.hash.is_some(),r.hash.unwrap_or_default(),
                r.hash.map_or(0,|_|self.sim.hash()),r.emitted.is_some(),r.emitted.unwrap_or_default(),
                r.emitted.map_or(0,|_|self.sim.emitted_digest()),false).unwrap()!=0 {
''')
    region('replay','            if saved.identity != identity','        }\n        if fault!(_options, DefaultSetup)', '''            let check=grbindings::ffi::gr_checkpoint_contract(
                saved.identity==identity||fault!(_options,IgnoreIdentity),
                schema(&saved.description)==h.schema||fault!(_options,IgnoreSchema),
                saved.description.tick_rate==h.tick_rate||fault!(_options,IgnoreRate),
                saved.arguments==h.initial_arguments||fault!(_options,IgnoreStartingArguments),
                saved.seed==h.seed,saved.tick.0,h.start_tick.0,h.end_tick.0).unwrap();
            match check {
                972=>return Err(refusal::checkpoint_identity()),
                973=>return Err(refusal::checkpoint_schema()),
                974=>return Err(refusal::starting_arguments()),
                975=>return Err(refusal::checkpoint_seed()),
                _=>{}
            }
''')
    region('rollback','        if self.frames.len() as u64 +','            && !fault!(self, UnboundedStall)','''        if grbindings::ffi::gr_slot(self.frames.len() as u64,self.window,self.sim.tick().0,
            self.frontier.0,adds,advance).unwrap()!=0
''')
    swap('rollback','if (old.tag(), old.bytes()) != (frame.tag(), frame.bytes())','if grbindings::ffi::gr_duplicate(old.tag() as u32,frame.tag() as u32,&old.bytes(),&frame.bytes()).unwrap()!=0')
    region('rollback','        if self.sim.confirmed_through().is_some_and','        let merged = self.merged(tick, false', '''        let confirmed=self.sim.confirmed_through();
        let oldest=self.checkpoints.first_key_value().unwrap().0;
        match grbindings::ffi::gr_receive(tick.0,self.frontier.0,oldest,
            confirmed.is_some() && !fault!(self,AcceptConfirmed),confirmed.map_or(0,|t|t.0)).unwrap(){
            995=>return Err(refusal::confirmed(tick.0)),
            996=>return Err(refusal::future(tick.0,now.0)),
            997=>{
                if fault!(self,KeepExpired){self.frames.set(tick.0,vec![frame]);}
                return Err(refusal::outside_window(tick.0,self.window,now.0));
            }
            _=>{}
        }
''')
    region('rollback','        if through >= self.sim.tick()', '        if let Some(recorder) = self','''        let end=self.recorder.as_ref().map(|r|r.capsule.end_tick().0);
        match grbindings::ffi::gr_confirm(through.0,self.sim.tick().0,end.unwrap_or_default(),
            end.is_some(),end.is_some_and(|t|self.checkpoints.contains_key(t))).unwrap(){
            998=>return Err(refusal::unrun()),
            999=>return Err(refusal::released()),
            _=>{}
        }
''')
    swap('rollback','if r.capsule.end_tick() != self.sim.tick() && r.full.is_none() {',
        'if grbindings::ffi::gr_rollback_finish(true,r.full.is_some(),r.capsule.end_tick().0,self.sim.tick().0).unwrap()!=0 {')
    region('history','        let at = usize::try_from(at)', '\n    }','''        // Lend one window at a time. Offset and total remain full width
        // even when the sink or caller buffer exceeds the slice ABI.
        let base=at-at%(SPILL_BYTES as u64);
        let mut src=usize::try_from(base).ok().and_then(|p| self.get(p..)).unwrap_or_default();
        let mut local=at-base;
        let mut copied=0;
        loop {
            let n=src.len().min(SPILL_BYTES);
            let end=copied+(out.len()-copied).min(SPILL_BYTES);
            copied+=grbindings::ffi::gr_sink_read(&src[..n],local,&mut out[copied..end]).unwrap() as usize;
            if n==src.len() || copied==out.len() {return Ok(copied);}
            src=&src[n..];
            local=0;
        }''')
    swap('history','if begins >= to || ends <= from {','if !grbindings::ffi::gr_intersects(begins.0,ends.0,from.0,to.0).unwrap() {')
    swap('history','if crate::capsule::digest(&bytes) != digest && !unchecked {',
        'if grbindings::ffi::gr_read_chunk(&bytes,len,digest).unwrap()!=0 && !unchecked {')
    swap('history','added.iter().map(|r| encoded(r).len()).sum::<usize>()','''{
            let sizes:Vec<_>=added.iter().map(|r|{
                let payloads:Vec<_>=r.frames.iter().map(|f|f.bytes().len() as u64).collect();
                let bytes=k::gr_total(&payloads,false).unwrap();
                k::gr_archive_bytes(r.hash.is_some(),r.emitted.is_some(),grbindings::width(r.frames.len()),bytes).unwrap()
            }).collect();
            k::gr_total(&sizes,false).unwrap()
        }''')
    swap('rule','fed: Option<exact_game_core::Tick>,','fed: grbindings::ffi::GrSupply,')
    swap('rule','fed: None,','fed: grbindings::ffi::gr_supply_new(sim.tick().0,sim.tick().0).unwrap(),')
    region('rule','        if tick >= self.capsule.end_tick()', '            for e in self','''        self.fed=grbindings::ffi::gr_supply_before(&self.fed,tick.0,self.capsule.end_tick().0).unwrap();
        if self.fed.code!=0 {return Err(refusal::outside(tick.0));}
        if self.fed.queue!=0 {
''')
    swap('recorder','if sim.tick() != Tick(0) || !sim.holding().is_empty() {',
        'if grbindings::ffi::gr_claim_start(sim.tick().0,!sim.holding().is_empty()).unwrap()!=0 {')
    def shim(name):
        return (type(src)('oracle/adapter')/(name+'.rs')).read_text()+'\n'
    region('capsule','    pub(crate) fn tag(', '/// The longest interval', '}\n')
    region('capsule','pub(crate) fn schema(', 'pub(crate) fn shapes(', shim('frame'))
    capsule=src/'capsule.rs'
    capsule.write_text(capsule.read_text().split('    pub(crate) fn record(')[0]+'}\n'+shim('capsule'))
    region('text','pub(crate) fn hex','fn parse<',shim('text'))
    region('text','    match len > MAX_CAPSULE_BYTES','\n}', '''    match grbindings::ffi::gr_text_room(w.as_bytes().len() as u64,payload as u64).unwrap(){
        0=>Ok(()),
        _=>Err(refusal::capsule_size(len,MAX_CAPSULE_BYTES)),
    }''')
    region('refusal','            #[cfg(not(all(target_arch', '        } )*', '            fragment(stringify!($name),vec![$(Slot::from($arg)),*])\n')
    region('refusal','macro_rules! refusals','    ($( $name',shim('fragment')+'macro_rules! refusals {\n')
    # Restore &'static str from K's numeric code without leaking a String.
    import re
    declarations=(src/'refusal.rs').read_text()
    codes=re.findall(r'= "E(\d{4})":',declarations)
    assert len(codes)==119
    arms=''.join(f'{int(c)}=>"E{c}",' for c in codes)
    with (src/'refusal.rs').open('a') as f:
        f.write("fn code_literal(id:u32)->&'static str{match id{"+arms+"_=>unreachable!()}}\n")
    region('cause','    match e.kind()','\n}', '''    let kind=match e.kind(){
        IntErrorKind::Empty=>0,IntErrorKind::InvalidDigit=>1,
        IntErrorKind::PosOverflow=>2,IntErrorKind::NegOverflow=>3,
        IntErrorKind::Zero=>4,_=>5,
    };
    match grbindings::ffi::gr_int_cause(kind).unwrap(){
        500=>int_empty(),953=>int_digit(),501=>int_over(),
        502=>int_under(),503=>int_zero(),504=>int_other(),_=>unreachable!(),
    }.0''')
    region('cause','    match e.error_len()', '\n}', '''    match grbindings::ffi::gr_utf8_cause(e.error_len().is_none()).unwrap(){
        954=>crate::refusal::utf8_invalid(e.error_len().unwrap(),e.valid_up_to()).0,
        955=>crate::refusal::utf8_incomplete(e.valid_up_to()).0,
        _=>unreachable!()
    }''')
    region('text','const NAMES:', 'fn utf8(', '')
    region('text','fn parse<','fn malformed(', '')
    text=src/'text.rs'
    text.write_text(text.read_text().split('fn frame(')[0]+shim('lines'))
    swap('codec','capsule::{digest, FrameData}', 'capsule::FrameData')
    with (src/'codec.rs').open('a') as f:
        f.write('\n#[cfg(all(test,debug_assertions))] use crate::capsule::digest;\n')
    region('codec','    if source.len() > MAX_CAPSULE_BYTES', '    Ok(out)', '''    use data::DecodeError;
    if grbindings::ffi::gr_binary_gate(source.len() as u64).unwrap()!=0 {
        return Err(refusal::capsule_size(source.len(),MAX_CAPSULE_BYTES));
    }
    let mut out=Vec::new();
    let mut at=0;
    loop {
        let part=grbindings::ffi::gr_next(source,at,crate::fault!(_options,TrailingParts),
            crate::fault!(_options,IgnoreDigest)).unwrap();
        let offset=part.at as usize;
        match part.code{
            900=>return Err(refusal::capsule_size(source.len(),MAX_CAPSULE_BYTES)),
            901=>return Err(malformed(match part.detail{
                0=>DecodeError::End{at:offset},
                1=>DecodeError::Invalid{at:offset,what:"a bool"},
                2=>DecodeError::Invalid{at:offset,what:"the end of the value"},
                3=>DecodeError::Invalid{at:offset,what:"a length within the bytes"},
                _=>unreachable!()
            })),
            902=>return Err(refusal::format()),
            903=>return Err(refusal::suffix()),
            904=>return Err(refusal::end_digest()),
            0=>{},
            _=>unreachable!()
        }
        if at!=0 {
            out.push(Part{tag:part.tag as u16,required:part.required!=0,
                bytes:source[part.body as usize..part.end as usize].to_vec()});
        }
        at=part.end;
        if at as usize==source.len(){break;}
    }
''')
    region('codec','        w.u16(self.tag);','\n    }','''        let mut bytes=vec![0;7+self.bytes.len()];
        let n=grbindings::ffi::gr_write_part(&mut bytes,0,self.tag as u32,self.required,&self.bytes).unwrap();
        assert_eq!(bytes.len(),n as usize);
        w.raw(&bytes);''')
    region('replay','        if h.identity != identity','        if !fault!(_options, IgnoreShapes)', '''        match grbindings::ffi::gr_replay_contract(h.identity==identity||fault!(_options,IgnoreIdentity),
                h.schema==schema(&d)||fault!(_options,IgnoreSchema),0,true,true).unwrap(){
            967=>return Err(refusal::identity()),
            968=>return Err(refusal::schema()),
            _=>{}
        }
''')
    region('replay','        if h.chance != d.chance','        let args = exact_game_data', '''        match grbindings::ffi::gr_replay_contract(true,true,0,h.chance==d.chance||fault!(_options,IgnoreChance),
                h.tick_rate==d.tick_rate||fault!(_options,IgnoreRate)).unwrap(){
            969=>return Err(refusal::chance()),
            970=>return Err(refusal::rate()),
            _=>{}
        }
''')
    region('replay','    let either = |name:', '    for (id, variants)', '')
    region('replay','            if after.is_some_and(|before| at < before)', '                    let by_print =', '''            let action=grbindings::ffi::gr_compatible(after.unwrap_or_default(),grbindings::width(at),v.print,n.print,
                v.name.as_bytes(),n.name.as_bytes(),_mode as u32).unwrap();
            after=Some(grbindings::width(at));
            match action{
                1=>return Err(changed((input,&n.name))),
                2=>{
''')
    region('replay','            } else if v.name.is_empty() || n.name.is_empty()', '        }\n    }\n    #[cfg(test)]','''                510=>return Err(refusal::unprinted()),
                3=>return Err(changed((input,&v.name))),
                _=>{}
            }
''')
    region('cause','/// The save format','fn nested(', '')
    region('cause','/// What a nested fragment','/// The standard library',shim('cause'))
    with (src/'cause.rs').open('a') as f:
        arms=''.join(f'{c}=>"E{c:04d}",' for c in range(120,177))
        f.write("fn cause_literal(id:u32)->&'static str{match id{"+arms+"_=>unreachable!()}}\n")
    region('events','fn value(', 'pub(crate) fn render(', shim('value'))
    region('events','/// Whether a value of this shape','/// Each declared variant', '')
    region('events','    match s {','\n}', '''    match grbindings::ffi::gr_event_alias(s.as_bytes()).unwrap(){
        1=>"press",2=>"release",3=>"args",4=>"messages",_=>s
    }''')
    swap('events','match len > self.room {','match !grbindings::ffi::gr_event_space(self.used as u64,w.as_bytes().len() as u64,more as u64).unwrap() {')
    swap('events','bytes.first() == Some(&PRINTED)','grbindings::ffi::gr_metadata_printed(bytes).unwrap()')
    swap('events','if printed { 16 } else { 8 }','grbindings::ffi::gr_metadata_minimum(printed).unwrap() as usize')
    region('events','            w.u32(v.tag);','\n        }','''            let mut data=vec![0;16+v.name.len()];
            let n=grbindings::ffi::gr_variant_write(&mut data,v.tag,v.print,v.name.as_bytes()).unwrap();
            assert_eq!(n as usize,data.len());
            w.raw(&data);''')
    swap('history','self.keeper.list.last().map(|c| c.0)','Some(self.keeper.last().0)')
    swap('history','self.keeper.list[self.keeper.list.len() - 1]', 'self.keeper.last()')
    swap('history','self.keeper.list[0].0','self.keeper.get(0).0')
    swap('history','self.records(*from, tick)?','self.records(from, tick)?')
    swap('history','self.keeper.list.last().expect("a start\'s checkpoint")','self.keeper.last()')
    swap('history','(*from, checkpoint.open().save())','(from, checkpoint.open().save())')
    swap('history','self.keeper.list.len()', 'self.keeper.len() as usize')
    swap('history','self.keeper.spacing','self.keeper.spacing()')
    swap('history','self.keeper.list.iter().map(|c| c.0)','self.keeper.ticks()')
    swap('replay','self.keeper.list[at].1 = checkpoint','self.keeper.replace(at,checkpoint)')
    swap('replay','self.keeper.list[0].1','self.keeper.get(0).1')
    swap('replay','self.keeper.list.iter().map(|(t, _)| *t)','self.keeper.ticks()')
    swap('rule','use exact_game_core::data::{Data, Reader, Shape};','use exact_game_core::data::{Data, Shape};')
    region('rule','impl Policy {','impl Recorder {',shim('rule'))
    swap('rule','if content && !fault!(self, ContentAdmitted) {','if grbindings::ffi::gr_recording_content(if content {6}else{0}).unwrap()==965 && !fault!(self, ContentAdmitted) {')
    region('rule','        let queued = sim.inputs_queued', '\n    }', '''        let mut q=grbindings::ffi::gr_take(self.seen as u64,self.queued.len() as u64).unwrap();
        loop {
            let reply=sim.inputs_queued(q.since as usize);
            q=grbindings::ffi::gr_taken(&q,reply.is_ok(),fault!(self,StaleCursor),
                sim.input_cursor() as u64,reply.as_ref().map_or(0,|v|v.len() as u64)).unwrap();
            match q.request {
                2=>continue,
                3=>{
                    assert_eq!(self.queued.len() as u64,q.first);
                    self.queued.extend(reply.unwrap());
                    assert_eq!(self.queued.len() as u64,q.next);
                    self.seen=q.since as usize;
                    return Ok(());
                }
                _=>return Err(refusal::cursor(reply.unwrap_err())),
            }
        }''')
    region('rule','            for e in self','\n        }\n        Ok(())','''            let frames=self.capsule.record(tick).frames;
            let counts:Vec<_>=frames.iter().map(|f|grbindings::width(f.events().len())).collect();
            let mut position=0;
            loop {
                let p=grbindings::ffi::gr_feed(&self.fed,&counts,position).unwrap();
                if p==u64::MAX {break;}
                let e=&frames[(p>>32) as usize].events()[(p & 0xffffffff) as usize];
                sim.input(e.clone()).map_err(crate::cause::call)?;
                position=p+1;
            }''')
    region('rule','        let Some(tick) = sim.tick()', '        let r = self.capsule.record', '''        let tick=grbindings::ffi::gr_supply_after(sim.tick().0).unwrap();
        if tick==u64::MAX {return Ok(());}
''')
    swap('rule','if sim.tick() != capsule.header().start_tick {',
        'let fed=grbindings::ffi::gr_supply_new(sim.tick().0,capsule.header().start_tick.0).unwrap();\n        if fed.code!=0 {')
    swap('rule','fed: grbindings::ffi::gr_supply_new(sim.tick().0,sim.tick().0).unwrap(),','fed,')
    swap('rule','false => Err(refusal::supplied(event.at.0)),','false=>match grbindings::ffi::gr_supply_input().unwrap(){518=>Err(refusal::supplied(event.at.0)),_=>unreachable!()},')
    region('rule','        if r.hash.is_some_and','            return Err(refusal::hash_differs', '''        if grbindings::ffi::gr_boundary(r.hash.is_some(),r.hash.unwrap_or_default(),
            r.hash.map_or(0,|_|sim.hash()),r.emitted.is_some(),r.emitted.unwrap_or_default(),
            r.emitted.map_or(0,|_|sim.emitted_digest()),false).unwrap()!=0 {
''')
    swap('recorder','pub(crate) struct Growth {','pub(crate) struct Growth {\n    decision:u32,')
    swap('recorder','Ok(Growth {','Ok(Growth {\n            decision:charge.code,')
    swap('recorder','fault!(self,DenseTicks),false).unwrap()','fault!(self,DenseTicks),self.rule.as_ref().is_some_and(|r|r.policy==Policy::History)).unwrap()')
    region('recorder',"        // A history's archive is bounded", '            let tick = growth.end', '''        if growth.decision==957 {
''')
    swap('history','self.held.archive += {', 'let added={')
    region('history','        if self.held.over.is_none() && due {','                self.held.over = Some(self.keeper.last().0);','''        let h=grbindings::ffi::GrHeld{archive:self.held.archive as u64,spilled:self.held.spilled,
            copied:self.held.copied,copied_at:self.copied_at,over:self.held.over.is_some() as u32,code:0};
        let next=grbindings::ffi::gr_history_after(&h,added as u64,sim.counters().bytes_copied(),self.limit,due).unwrap();
        self.held.archive=next.archive as usize;
        self.held.copied=next.copied;
        self.copied_at=next.copied_at;
        if h.over==0 && due {
            if next.over!=0 {
''')
    region('history','        match self.held.archive > SPILL_BYTES','        let records = &mut self.recorder.capsule.records;', '''        match grbindings::ffi::gr_history_spill(&next,false,false,0).unwrap().code {
            515=>self.spill(next),
            _=>Ok(())
        }
    }
    fn spill(&mut self,held:grbindings::ffi::GrHeld)->Result<(),Error>{
        let Some(sink)=self.sink.as_mut() else{
            let e=refusal::spill_none(SPILL_BYTES);
            self.failed=Some(e.clone());
            return Err(e);
        };
''')
    swap('history','if sink.write(w.as_bytes()).is_err() && !fault!(self, SpillCountsFailed) {','''let written=sink.write(w.as_bytes()).is_ok() || fault!(self,SpillCountsFailed);
        let next=grbindings::ffi::gr_history_spill(&held,true,written,w.as_bytes().len() as u64).unwrap();
        if next.code==516 {''')
    swap('history','self.held.spilled += len;\n        self.held.archive = 0;', 'self.held.spilled=next.spilled;\n        self.held.archive=next.archive as usize;')
    for step in ('resimulated_ticks: 0','resimulated_ticks'):
        region('rollback','        Ok(RollbackReport {\n            '+step+',','\n    }','''        let report=grbindings::ffi::gr_report(self.sim.tick().0,self.frontier.0,
            '''+('0' if ':' in step else step)+''',before.pages_copied(),after.pages_copied(),before.bytes_copied(),after.bytes_copied()).unwrap();
        Ok(RollbackReport{
            resimulated_ticks:report.resimulated,
            paused_behind:(report.paused!=0).then_some(Tick(report.paused)),
            pages_copied:report.pages,
            bytes_copied:report.bytes,
        })''')
    region('rollback','    fn catch_up(', '    fn paused_behind(',shim('attempt'))
    region('codec','    pub(crate) fn parts(&self)', '    pub fn encode(&self)', '}\n'+shim('parts')+'impl Capsule {\n')
    region('codec','    let mut r = Reader::new(bytes);\n    let ordinal = r.u64()', '\n}\n\nimpl Capsule {', """    let trust=false;
    #[cfg(debug_assertions)]
    let trust=trust||_options.trust_counts;
    let f=grbindings::ffi::gr_frame_open(bytes,trust).unwrap();
    if f.code==929 {
        return Err(refusal::count(f.events as usize,f.at as usize,bytes.len()-12));
    }
    frame_body(bytes,f,false).map_err(malformed)""")
    with (src/'codec.rs').open('a') as f:
        f.write('\n'+shim('payload'))
    swap('codec','if all.last().map(|p| p.tag) != Some(255) && !crate::fault!(_options, TrailingParts) {',
        'if grbindings::ffi::gr_wire_end(all.last().map_or(0,|p|p.tag as u32),crate::fault!(_options,TrailingParts)).unwrap()!=0 {')
    region('codec','        data::shared_sort_by(&mut checkpoints', '        let header = Header {','''        let ticks:Vec<_>=checkpoints.iter().map(|(t,_)|t.0).collect();
        let mut order=vec![0;ticks.len()];
        let mut work=vec![0;ticks.len()];
        let sorted=grbindings::ffi::gr_checkpoints(&ticks,&mut order,&mut work).unwrap();
        #[cfg(all(test,debug_assertions))]
        if let Some(work)=&_options.checkpoint_work{work.set(work.get()+sorted.comparisons);}
        if sorted.code==910{return Err(refusal::duplicate_checkpoint());}
        assert_eq!(sorted.code,0);
        let mut objects:Vec<_>=checkpoints.into_iter().map(Some).collect();
        let checkpoints=order.into_iter().map(|i|objects[i as usize].take().unwrap()).collect();
        let mut index=0;
        let mut take=|tag:u16|{
            let field=grbindings::ffi::gr_header_at(&state,index).unwrap();
            assert_eq!(field as u16,tag);
            index+=1;
            if field>65535{return Err(refusal::missing_header(tag));}
            Ok(headers[field as usize].take().unwrap())
        };
''')
    swap('history','use exact_game_core::data::{Data, Reader, Writer};','use exact_game_core::data::Writer;')
    swap('history','chunks: Vec<(Tick, u64, u64, u64)>,','chunks: Vec<u64>,')
    region('history','        let len = w.as_bytes().len() as u64;', '        records.clear();','''        let mut entry=[0;4];
        assert!(k::gr_publish_chunk(&mut entry,records[0].tick.0,at,w.as_bytes()).unwrap());
        self.chunks.extend(entry);
''')
    region('history','        let ends = self.chunks.iter()', '            let mut bytes = vec!', '''        let mut index=0;
        loop {
            let request=k::gr_chunk(&self.chunks,index,memory.first().map_or(u64::MAX,|r|r.tick.0),from.0,to.0).unwrap();
            if request.request==0 {break;}
            index=request.index;
            let (at,len,digest)=(request.offset,request.length,request.digest);
''')
    swap('history','out.retain(|r| r.tick >= from && r.tick < to);','out.retain(|r| k::gr_in_span(r.tick.0,from.0,to.0).unwrap());')
    swap('history','if tick < start || tick > self.recorder.capsule.end_tick() {','if k::gr_history_at(start.0,self.recorder.capsule.end_tick().0,tick.0).unwrap()!=0 {')
    history=src/'history.rs'
    history.write_text(history.read_text().split('/// Plays `records`')[0]+shim('archive'))
    swap('history','self.extend_from_slice(bytes);','''let at=self.len();
        self.resize(at+bytes.len(),0);
        for (dst,src) in self[at..].chunks_mut(SPILL_BYTES).zip(bytes.chunks(SPILL_BYTES)) {
            assert_eq!(k::gr_sink_write(dst,src).unwrap() as usize,src.len());
        }''')
    swap('history','capsule.checkpoints.retain(|(at, _)| *at > from);',
        '''let ticks:Vec<_>=capsule.checkpoints.iter().map(|(t,_)|t.0).collect();
        let retire=k::gr_history_cut(&ticks,from.0).unwrap();
        capsule.checkpoints.drain(..retire as usize);''')
    region('history','            if read.ok() != Some(bytes.len())', '            out.extend(decoded', '''            let ok=read.is_ok();
            let count=read.unwrap_or_default() as u64;
            if k::gr_history_completed(&bytes,count,digest,ok,fault!(self,SpillDigestUnchecked)).unwrap()!=0 {
                return Err(refusal::sink_read(at));
            }
''')
    swap('history','if h.over==0 && due {\n            if next.over!=0 {','''let action=k::gr_history_keep(h.over!=0,due,next.over!=0,self.keeper.find(tick).is_ok()).unwrap();
        if action!=0 {
            if action==1 {''')
    swap('history','self.records(capsule.header.start_tick, capsule.end_tick())?', 'self.records(Tick(k::gr_history_export(capsule.header.start_tick.0,self.keeper.last().0.0,false).unwrap()),capsule.end_tick())?')
    swap('history','let (from, save) = (from, checkpoint.open().save());','let (from,save)=(Tick(k::gr_history_export(self.recorder.capsule.header.start_tick.0,from.0,true).unwrap()),checkpoint.open().save());')
    swap('recorder','assert!(hash_every > 0,','let interval=grbindings::ffi::gr_record_interval(hash_every).unwrap();\n        assert!(interval!=1,')
    swap('recorder','hash_every <= crate::capsule::HASH_INTERVAL_CEILING,','interval!=2,')
    swap('recorder','every > 0 && every.is_multiple_of(POLICY_HASH_EVERY),','grbindings::ffi::gr_record_period(POLICY_HASH_EVERY,every,true).unwrap(),')
    swap('recorder','ticks == 0 || ticks.is_multiple_of(self.capsule.header.hash_every),','grbindings::ffi::gr_record_period(self.capsule.header.hash_every,ticks,false).unwrap(),')
    for _ in range(2):
        region('recorder','        let parts = capsule\n','        let len = MAGIC.len() + parts + part(8);\n','''        let payloads:Vec<_>=capsule.parts().iter().map(|p|p.bytes.len() as u64).collect();
''')
        swap('recorder','        let payloads:Vec<_>=capsule.parts().iter().map(|p|p.bytes.len() as u64).collect();\n        let len = MAGIC.len() + parts + part(8);','''        let sizes:Vec<_>=capsule.parts().iter().map(|p|p.bytes.len() as u64).collect();
        let len=grbindings::ffi::gr_record_length(&sizes).unwrap() as usize;''')
    region('recorder','            let parts = c.parts()', '\n        }','''            let sizes:Vec<_>=c.parts().iter().map(|p|p.bytes.len() as u64).collect();
            self.len=grbindings::ffi::gr_record_length(&sizes).unwrap() as usize;''')
    swap('recorder','codec::{MAGIC, MAX_CAPSULE_BYTES}', 'codec::MAX_CAPSULE_BYTES')
    region('recorder','        if let Some(sim) = sim.filter','\n    }','''        let action=grbindings::ffi::gr_log(false,sim.is_some(),true,self.recording.is_some(),
            self.recording.as_ref().is_some_and(InputRecording::is_attached)).unwrap();
        if action==4 {
            if let Err(e)=self.take(sim.unwrap()){self.full.get_or_insert(e);}
        }
        if action==3 {self.recording=None;}
        else if action==4 {self.recording.as_mut().unwrap().detach();}
''')
    region('recorder','        if *sim.lifetime() != self.lifetime {', '                self.recording = Some(', '''        match grbindings::ffi::gr_log(true,true,*sim.lifetime()==self.lifetime,self.recording.is_some(),
            self.recording.as_ref().is_some_and(InputRecording::is_attached)).unwrap(){
            960=>return Err(refusal::recorder_history()),
            5=>{},
            1=>self.recording.as_mut().unwrap().attach(),
            _=>{
''')
    region('recorder','        match (\n            &self.full,','\n    }','''        match grbindings::ffi::gr_recording_status(self.full.is_some(),
            self.recording.as_ref().is_some_and(InputRecording::is_attached)).unwrap(){
            1=>Err(self.full.clone().unwrap()),514=>Err(refusal::detached()),_=>Ok(())
        }''')
    swap('recorder','for (queued, e) in std::mem::take(&mut self.queued) {\n            if queued != tick {','''let mut cursor=grbindings::ffi::gr_queue().unwrap();
        for (queued,e) in std::mem::take(&mut self.queued){
            cursor=grbindings::ffi::gr_queued(&cursor,tick.0,queued.0,crate::events::category(&e) as u32).unwrap();
            if cursor.code==963 {''')
    swap('recorder','let ordinal = frames.len() as u64;\n            let frame = match crate::events::category(&e) {','let ordinal=cursor.ordinal;\n            let frame=match cursor.tag {')
    swap('recorder','if frames.last().is_none_or(|last| last.tag() != frame.tag()) {','if cursor.append!=0 {')
    swap('recorder','if sim.confirmed_through().is_some_and(|t| t >= tick) {','if grbindings::ffi::gr_record_release(sim.confirmed_through().is_some(),sim.confirmed_through().map_or(0,|t|t.0),tick.0).unwrap() {')
    swap('recorder','c.records.retain(|r| r.tick >= tick);','c.records.retain(|r|grbindings::ffi::gr_roll_keep(r.tick.0,tick.0,false).unwrap());')
    swap('recorder','c.checkpoints.retain(|(at, _)| *at > tick);','c.checkpoints.retain(|(at,_)|grbindings::ffi::gr_roll_keep(at.0,tick.0,true).unwrap());')
    swap('recorder','if matches!(e.kind, exact_game_core::InputKind::Content { .. }) {','if grbindings::ffi::gr_recording_content(if matches!(e.kind,exact_game_core::InputKind::Content{..}) {6}else{0}).unwrap()!=0 {')
    region('recorder','        self.capsule.records.extend(growth.record);','\n    }','''        let q=grbindings::ffi::gr_commit(grbindings::width(self.capsule.records.len()),grbindings::width(self.capsule.checkpoints.len()),
            growth.end.0,growth.len as u64,growth.chain,growth.record.is_some(),growth.save.is_some()).unwrap();
        if q.publish!=0 {self.capsule.records.insert(q.record_index as usize,growth.record.unwrap());}
        if q.checkpoint!=0 {self.capsule.checkpoints.insert(q.save_index as usize,growth.save.unwrap());}
        self.capsule.header.end_tick=Tick(q.end);
        self.chain=q.chain;
        self.len=q.length as usize;''')
    region('rollback','    fn confirm_content(', '    pub fn deliver(',shim('confirm'))
    region('rollback','            if frame.tick() != tick {','                if grbindings::ffi::gr_duplicate', '''            let ordinals:Vec<_>=frames.iter().map(Frame::ordinal).collect();
            let found=grbindings::ffi::gr_prior(&ordinals,frame.tick().0,tick.0,frame.ordinal()).unwrap();
            if found>u32::MAX as u64{return Err(refusal::frontier_tick(tick.0));}
            if let Some(old)=frames.get(found as usize){
''')
    swap('rollback','frames.sort_by_key(Frame::ordinal);','''let keys:Vec<_>=frames.iter().map(Frame::ordinal).collect();
        let mut order=vec![0;keys.len()*2];
        let mut work=vec![0;order.len()];
        assert_eq!(grbindings::ffi::gr_frames_begin(&keys,&mut order,&mut work).unwrap().request,0);
        let mut objects:Vec<_>=frames.into_iter().map(Some).collect();
        let frames=order.chunks_exact(2).map(|p|objects[p[1] as usize].take().unwrap()).collect();''')
    region('rollback','        if self.sim.is_paused() {','        let mut frames = self.frames.get', '''        let last=staged.last().map(|c|c.tick().0);
        let source=grbindings::ffi::gr_staged(self.sim.is_paused(),last.is_some(),tick.0,last.unwrap_or_default()).unwrap();
        if source!=0 {
            let checkpoint=match source{
                1=>staged.last(),
                _=>self.checkpoints.get(tick.0),
            }.expect("stalled checkpoint");
            self.sim.restore(checkpoint).map_err(cause::call)?;
        }
''')
    swap('rollback','tick.0 - r.capsule.end_tick().0 >= self.window','grbindings::ffi::gr_rollback_advance(tick.0,r.capsule.end_tick().0,self.window,true).unwrap()!=0')
    swap('rollback','self.sim.tick().0.saturating_sub(self.window)','grbindings::ffi::gr_oldest(self.sim.tick().0,self.window).unwrap()')
    region('replay','    fn step_inner(', '    /// A recorded tick',shim('run_ticks'))
    region('replay','        let saved = saved\n', '        if let Some((tick, bytes)) = saved {','''        let ticks:Vec<_>=saved.iter().map(|(t,_)|t.0).collect();
        let index=grbindings::ffi::gr_restore(&ticks,target.0,kept.0).unwrap();
        let saved=saved.get(index as usize);
''')
    region('replay','/// The index of the last of a tick-ordered', '/// A capsule\'s input contract', '')
    swap('replay','if r.hash != Some(loaded.hash()) || r.emitted != Some(loaded.emitted_digest()) {','''if grbindings::ffi::gr_boundary(r.hash.is_some(),r.hash.unwrap_or_default(),loaded.hash(),
                r.emitted.is_some(),r.emitted.unwrap_or_default(),loaded.emitted_digest(),true).unwrap()!=0 {''')
    region('replay','        let mut sim = match &capsule.starting_save', '        if sim.tick() != h.start_tick {','''        let mut sim = match grbindings::ffi::gr_open_mode(capsule.starting_save.is_some(),_options.source.is_some()).unwrap(){
            1|2=>load(capsule.starting_save.as_ref().unwrap(),_options.source.as_ref()).map_err(self::load)?,
            3=>Sim::new_with::<G>(args,h.seed,identity,_options.source.as_ref().unwrap(),&_options.starts).map_err(registration)?,
            4=>Sim::new::<G>(args,h.seed,identity).map_err(registration)?,
            _=>unreachable!()
        };
''')
    region('replay','    fn fields(a: &[Field]', '    let saved = Inputs::read', '')
    swap('replay','use exact_game_core::data::{variant_id, Field, Shape};','use exact_game_core::data::{variant_id, Shape};')
    region('replay','    let at = match shape {','\n}',shim('shape'))
    region('events','                variants.push(Declared {','\n            }','''                let v=grbindings::ffi::gr_variant_read(bytes,grbindings::width(r.position()),printed).unwrap();
                if v.code!=0 {
                    let at=v.at as usize;
                    use exact_game_data::DecodeError;
                    return Err(malformed(if v.code==1{DecodeError::End{at}}else{
                        DecodeError::Invalid{at,what:if v.why==4{"UTF-8"}else{"a length within the bytes"}}
                    }));
                }
                r.take(v.end as usize-r.position()).map_err(malformed)?;
                variants.push(Declared{tag:v.tag,print:v.fingerprint,name:std::str::from_utf8(&bytes[v.start as usize..v.end as usize]).unwrap().to_owned()});''')
    region('events','    let (at, player) = stamp','    let mut w = Writer::new();','''    let separator=grbindings::ffi::gr_event_stamp(stamp.as_bytes()).unwrap();
    if separator==u32::MAX{return Err(refusal::event_stamp());}
    let (at,player)=(&stamp[1..separator as usize],&stamp[separator as usize+1..]);
''')
    swap('events','p[0].0 == p[1].0 && p[0].1 != p[1].1','grbindings::ffi::gr_name_pair(p[0].1.as_bytes(),p[1].1.as_bytes(),p[0].0==p[1].0).unwrap()==932')
    swap('lib','$value.fault == crate::Fault::$variant',
         'grbindings::ffi::gr_fault(true,$value.fault as u32,crate::Fault::$variant as u32).unwrap()')
    region('lib','        #[cfg(not(test))]','    }};', '''        #[cfg(not(test))]
        { grbindings::ffi::gr_fault(false,0,0).unwrap() }
''')
    region('events','    fn walk(shape:', '    write(shape, &enums)', shim('metadata'))
    region('events','/// Each enum an input event holds', '/// One declared variant', '''pub(crate) fn print(id:u64, tag:u32)->u64 {
        grbindings::ffi::gr_fingerprint(id,tag,cfg!(exact_game_two_contacts)).unwrap()
    }
''')
    swap('events','InputEvent, InputKind, PointerPhase','InputEvent, InputKind')
    region('events','    let at = names.binary_search_by_key','\n}', '''    let keys:Vec<u64>=names.iter().flat_map(|&((id,t),_)| [id,u64::from(t)]).collect();
    let at=grbindings::ffi::gr_named(&keys,key.0,key.1).unwrap();
    names.get(at as usize).map(|row| &row.1)''')
    swap('events','    shared_sort_by(&mut names, |a, b| a.0.cmp(&b.0));','''    let keys:Vec<u64>=names.iter().flat_map(|&((id,t),_)| [id,u64::from(t)]).collect();
    let mut order=vec![0;names.len()];
    let mut work=vec![0;names.len()];
    assert!(grbindings::ffi::gr_name_order(&keys,&mut order,&mut work).unwrap());
    let mut names:Names=order.into_iter().map(|i| std::mem::take(&mut names[i as usize])).collect();''')
    swap('events','fnv1a, shared_sort_by, Named, Printed, Reader','Reader')
    swap('rollback','use exact_game_data::KeyMap;',shim('timeline'))
    for typ in ('Checkpoint','Vec<Frame>'):
        swap('rollback',f'KeyMap<u64, {typ}>',f'Timeline<{typ}>')
    swap('rollback','let mut checkpoints = KeyMap::new();','let mut checkpoints = Timeline::new();')
    swap('rollback','frames: KeyMap::new(),','frames: Timeline::new(),')
    for store in ('frames','checkpoints'):
        swap('rollback',f'self.{store}.retain(|t, _| t >= oldest.0);',f'self.{store}.retire(oldest.0, 3);')
    swap('history','        Ok(Self {\n            keeper:', '''        let h=grbindings::ffi::gr_history_start(sim.counters().bytes_copied()).unwrap();
        Ok(Self {
            keeper:''')
    swap('history','held: Held::default(),\n            copied_at: sim.counters().bytes_copied(),','''held: Held{archive:h.archive as usize, spilled:h.spilled, copied:h.copied, ..Held::default()},
            copied_at: h.copied_at,''')
    region('replay','        match std::panic::catch_unwind(', '\n    }', '''        let step=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.step_inner(target, &mut attempted)
        }));
        let action=grbindings::ffi::gr_recovery(step.is_err(),matches!(&step,Ok(Err(_))),
            fault!(self,ForgetFailure),fault!(self,KeepPoison)).unwrap();
        if action&2!=0 {self.sim=self.good.open();}
        let result=if action&4!=0 {Err(refusal::callback_panicked(attempted.0))}
                   else {step.unwrap()};
        if action&1!=0 {self.halted=result.as_ref().err().cloned();}
        result''')
    region('replay','        step.map_err(|_| {','\n    }','''        let action=grbindings::ffi::gr_recovery(step.is_err(),false,false,false).unwrap();
        if action&2!=0 {self.sim=self.good.open();}
        if action&4!=0 {
            let e=refusal::callback_panicked(tick);
            if action&1!=0 {self.halted=Some(e.clone());}
            return Err(e);
        }
        Ok(step.unwrap())''')
    swap('rollback','assert!(window > 0,','assert!(grbindings::ffi::gr_window_valid(window).unwrap(),')

    region('replay', '    for (id, variants) in &saved.enums {', '        let mut after = None;', '''    let ids:Vec<_>=now.enums.iter().map(|(id,_)|*id).collect();
    for (id, variants) in &saved.enums {
        let group=grbindings::ffi::gr_first_key(&ids,*id).unwrap();
        let declared=now.enums.get(group as usize).map_or(&[][..],|(_,rows)|rows.as_slice());
        let keys:Vec<_>=declared.iter().map(|v|grbindings::ffi::GrVariantKey{tag:v.tag,fingerprint:v.print}).collect();
''')
    swap('replay','let Some(at) = declared.iter().position(|n| n.tag == v.tag) else {','''let key=grbindings::ffi::gr_match_key(&keys,v.tag,v.print).unwrap();
            let at=key.position as usize;
            let Some(n)=declared.get(at) else {''')
    swap('replay','            let n = &declared[at];','')
    swap('replay','let by_print = declared.iter().find(|d| d.print == v.print);','let by_print=declared.get(key.by_print as usize);')

    region('events','    let kind = root\n','    let mut names = Names::new();','''    let tags:Vec<_>=root.fields.iter().map(|f|u64::from(f.tag)).collect();
    let at=grbindings::ffi::gr_first_key(&tags,2).unwrap();
    let kind=root.fields.into_iter().nth(at as usize).ok_or_else(refusal::kind_shape)?.shape;
''')
    swap('events','if names.iter().any(|(_, name)| name.is_empty()) {','''let widths:Vec<_>=names.iter().map(|p|p.1.len() as u64).collect();
    if (grbindings::ffi::gr_first_key(&widths,0).unwrap() as usize)<widths.len() {''')
    region('events','    if names\n        .windows(2)','    Ok((kind, names))','''    let pairs:Vec<_>=names.windows(2).map(|p|
        grbindings::ffi::gr_name_pair(p[0].1.as_bytes(),p[1].1.as_bytes(),p[0].0==p[1].0).unwrap()).collect();
    let mut rows=vec![0;names.len()];
    let count=grbindings::ffi::gr_unique_names(&pairs,&mut rows).unwrap();
    if count==u32::MAX {return Err(refusal::name_conflict());}
    let names=rows[..count as usize].iter().map(|&i|std::mem::take(&mut names[i as usize])).collect();
''')
    region('events','    let named = |(_, variants):','    let (shape, names) = contract(shapes)?;', '''    let widths:Vec<_>=inputs.enums.iter().flat_map(|(_,variants)|variants).map(|v|v.name.len() as u64).collect();
    if (grbindings::ffi::gr_first_key(&widths,0).unwrap() as usize)<widths.len(){return Ok(());}
''')

    with (src/'codec.rs').open('a') as f:
        f.write('\n'+shim('encoding')+shim('saved'))
    swap('codec','tick: data::decode(&p.bytes).map_err(malformed)?,','tick: Tick(scalar_read(tag,&p.bytes)?.value),')
    swap('codec','Sim::inspect(&p.bytes)','saved(&p.bytes,false)')
    swap('codec','data::decode::<Identity>(&take(1)?).map_err(malformed)?','''{
                let id=scalar_read(1,&take(1)?)?;
                Identity{logic:id.value,content:id.content}
            }''')
    swap('codec','data::decode(&take(4)?).map_err(malformed)?','scalar_read(4,&take(4)?)?.value as u32')
    swap('codec','data::decode::<Tick>(&take(8)?).map_err(malformed)?','Tick(scalar_read(8,&take(8)?)?.value)')
    swap('codec','data::decode(&take(9)?).map_err(malformed)?','Tick(scalar_read(9,&take(9)?)?.value)')
    for tag in (5,6,10,11,13):
        swap('codec',f'data::decode(&take({tag})?).map_err(malformed)?',f'scalar_read({tag},&take({tag})?)?.value')
    swap('history','Sim::inspect(&save)','crate::codec::saved(&save,false)')
    swap('history','            .arguments;','            .arguments.to_vec();')
    swap('history','w.len(records.len());','w.raw(&crate::codec::scalar_bytes(4,records.len() as u64,0));')
    swap('history','w.bytes(&encoded(r))','w.raw(&crate::codec::block(None,&encoded(r)))')
    swap('capsule','            w.u16(frame.tag());\n            w.bytes(&frame.bytes());',
         '            w.raw(&crate::codec::block(Some(frame.tag()),&frame.bytes()));')

    region('text','fn utf8(', '#[track_caller]', '')
    swap('text','let len = w.as_bytes().len() + 7 + payload;', 'let len = grbindings::ffi::gr_part_size(grbindings::width(w.as_bytes().len()),grbindings::width(payload)).unwrap() as usize;')
    swap('text','room(w, hex.len() / 2)?;', 'room(w, grbindings::ffi::gr_hex_size(grbindings::width(hex.len())).unwrap() as usize)?;')
