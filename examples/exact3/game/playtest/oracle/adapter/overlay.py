from pathlib import Path
import shutil
import re

def overlay(src):
    here = Path(__file__).parent
    stdio = src/'stdio.rs'
    stdio.write_text(stdio.read_text().split('/// Standard RFC 4648 base64 encoder')[0]
                     + (here/'codec.rs').read_text())
    shutil.copy(here/'looks.rs',src/'actionability.rs')
    shutil.copy(here/'gestures.rs',src/'gestures.rs')
    f=src/'session/input.rs'
    code=f.read_text()
    start=code.index('        let gid',code.index('    pub fn drag_leased('))
    end=code.index('    pub fn message(',start)
    code=code[:start]+'''        self.flick_leased(player,view,from_px,to_px,steps,true,view_size_px,scale,gesture_id)
    }

'''+code[end:]
    f.write_text(code[:code.index('    if !x_px.is_finite()')]+'''
    let kind=match phase {
        PointerPhase::Down=>0, PointerPhase::Move=>1, PointerPhase::Up=>2, PointerPhase::Cancel=>3
    };
    let point=[x_px,y_px];
    let (_,mut events)=crate::gestures::plan(kind,Player(0),view,point,point,0,0,false,view_size_px,scale,Tick(0),0)?;
    let InputKind::Pointer(ptr)=events.pop().unwrap().kind else {unreachable!()};
    Ok(ptr)
}
''')
    f=src/'json/parse.rs'
    f.write_text(f.read_text().split("use exact_game_data")[0].replace(", MAX_JSON_DEPTH","").replace(", PointerPhase","")+(here/'parse.rs').read_text())
    session=src/'session.rs'
    code=session.read_text()
    def splice(code,begin,end,body):
        i=code.index(begin)
        j=code.index(end,i+len(begin))
        return code[:i]+body+'\n'+code[j:]
    code=splice(code,'#[derive(Clone, Copy, Debug, PartialEq)]\npub(crate) struct ActivePointer','/// A checkpoint','')
    code=splice(code,'    pub fn active_gesture(','    pub fn sim(','')
    code=splice(code,'    pub(crate) active_pointers:', '    look_provider:', '    leases: Vec<u8>,')
    code=splice(code,'            active_pointers: BTreeMap::new()', '            look_provider:', '            leases: Vec::new(),')
    code=splice(code,'        self.active_pointers = slot.', '        self.events_ring.clear()', '        self.leases = self.directory[info[2] as usize..info[3] as usize].to_vec();')
    session.write_text(code.replace('use std::collections::{BTreeMap, BTreeSet};',''))
    f=src/'session/input.rs'
    code=splice(f.read_text(),'    fn validate_gesture_id','    pub fn press(',(here/'input.rs').read_text())
    code=code.replace('ActivePointer, GestureLease,','').replace(', MAX_GESTURE_ID_BYTES, MAX_RETIRED_GESTURES','').replace('use std::collections::BTreeSet;','')
    code=splice(code,'        let pointers: Vec<','        let actions =','''        let pointers=self.active_rows(3,player.0 as u32);''')
    code=splice(code,'        match phase {','        Ok(())','''        self.pointer_state(player,gid.as_deref(),view,[x_px,y_px],view_size_px,scale,phase);''')
    f.write_text(code)
    f=src/'session/observe.rs'
    f.write_text(splice(f.read_text(),'        let active_gestures:', '        Observation {','''        let active_gestures=self.active_rows(1,256).into_iter().map(|i|{
            let p=i.player as u8;
            (p,self.active_gesture(exact_game_core::Player(p)).unwrap().to_owned())
        }).collect();
        let active_pointers=self.active_rows(3,256).into_iter().map(|i|{
            (i.player as u8,i.view)
        }).collect();'''))
    (src/'lib.rs').write_text((src/'lib.rs').read_text()+'\nmod clock;\n')
    shutil.copy(here/'clock.rs',src/'clock.rs')
    f=src/'types.rs'
    code=splice(f.read_text(),'impl Cmp {','/// Predicate halting','')
    code=splice(code,'impl StopOn {','/// Exact reason','''impl StopOn {
        pub fn validate(&self,max_budget:u64)->Result<(),PlaytestError>{
            let mut buf=Vec::new();
            crate::clock::nodes(self,&mut buf,&mut Vec::new(),0);
            crate::clock::validate(&buf,max_budget).map(|_|())
        }
    }''')
    f.write_text(code)
    code=splice(session.read_text(),'    pub fn step(', '    fn admit_event(', (here/'advance.rs').read_text())
    code=code.replace('use observe::{eval_level_stop, eval_post_tick_stop};','')
    code=code.replace('pub(crate) total_ticks_run: u64,','clock:[u64;4],')
    code=code.replace('events_ring: Vec<(Tick, String)>,','events_ring: Vec<u8>,event_handles:Vec<Option<String>>,')
    code=code.replace('    dropped_events: u64,','').replace('MAX_CHECKPOINTS, MAX_EVENTS_RETAINED,','MAX_CHECKPOINTS,')
    code=splice(code,'            total_ticks_run: 0,','            last_observed_facts:', '''            clock:[0;4],
            events_ring:Vec::new(),event_handles:vec![None;crate::MAX_EVENTS_RETAINED],''')
    code=code.replace('total_ticks_run: self.total_ticks_run','total_ticks_run: self.clock[0]')
    code=code.replace('self.total_ticks_run = slot.total_ticks_run;', 'pt::pt_session(&mut self.clock,0,info[1]).unwrap();')
    code=code.replace('self.dropped_events = 0;','self.event_handles.fill(None);')
    code=code.replace('if limit == 0 {','if !pt::pt_limit(limit as u64).unwrap() {')
    code=splice(code,'        if self.sim.is_paused() {','\n    }\n}',(here/'export.rs').read_text())
    code=code.replace('RecordedDrive, RecordedInput, RecordedPin,','RecordedInput,')
    shutil.copy(here/'wire.rs',src/'wire.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('mod wire;\n')
    session.write_text(code)
    f=src/'session/observe.rs'
    code=f.read_text().split('fn eval_threshold(')[0]+(here/'delta.rs').read_text()
    code=code.replace('    Cmp, FactValue','    FactValue').replace('PlaytestError, StopOn, StopReason,','PlaytestError,')
    code=code.replace('if self.looks_need_reset {','let req=pt::pt_look_request(self.looks_need_reset,self.looks_dirty).unwrap();\n        if req==1 {')
    code=code.replace('else if self.looks_dirty {','else if req==2 {')
    code=splice(code,'        let need_facts =','        let mut facts_map','''        let plan=pt::pt_plan_channels(mask.0,self.look_provider.is_some(),self.audio_probe.is_some(),self.frame_capture.is_some()).unwrap();
        let need_facts=plan.read!=0;''')
    code=code.replace('total_ticks_run: self.total_ticks_run','total_ticks_run: self.clock[0]')
    code=splice(code,'        let (events, dropped_events)', '        let looks =', '''        let dropped_events=self.clock[3];
        let events=if mask.contains(ObserveMask::EVENTS){
            let mut rows=vec![pt::PtEvent::default();crate::MAX_EVENTS_RETAINED];
            let n=pt::pt_drain(&self.events_ring,&mut self.clock,&mut rows).unwrap();
            let result=rows[..n as usize].iter().map(|r|{
                let name=if r.external!=0 {
                    self.event_handles[r.external as usize-1].take().unwrap()
                }else{
                    String::from_utf8(self.events_ring[r.start as usize..r.end as usize].to_vec()).unwrap()
                };
                (Tick(r.tick),name)
            }).collect();
            self.events_ring.clear();
            Some(result)
        }else{None};''')
    f.write_text(code)
    for f in [src/'clock.rs',src/'actionability.rs']:
        f.write_text(f.read_text().replace('#[cfg(not(stock))]',''))
    f=src/'types.rs'
    code=splice(f.read_text(),'    pub fn default_phase','/// Deterministic semantic',(here/'errors.rs').read_text())
    f.write_text(code)
    shutil.copy(here/'json.rs',src/'json.rs')
    f=src/'types.rs'
    # Give Rust's static references a backing string from the K literals.
    source=(here.parent.parent/'request.lsrk').read_text()
    table=''.join(re.search('const '+key+r': Slice\[u8\]=b"([a-z0-9_ ]+)"',source)[1]
                  for key in ('PT_CODES','PT_ERROR_PHASES','PT_KEYS'))
    names='const NAMES:&str="'+table+'";\n'+(here/'names.rs').read_text()
    code=splice(f.read_text(),'impl ErrorPhase {','/// Structured refusal',names)
    code=splice(code,'    pub fn code(', '    pub(crate) fn parts', """    pub fn code(&self)->&'static str{name(0,self.parts().0)}""")
    f.write_text(code)
    f=src/'stdio.rs'
    code=splice(f.read_text(),'    let mut raw = Vec::new();','fn input_difference',(here/'stream.rs').read_text())
    code=splice(code,'        for step in 0..target_tick {','        let capsule = recorder.finish()', '''        let mut step=0;
        let mut advanced=false;
        loop {
            let pending=inputs.peek().map(|x|x.enqueue.0);
            match pt::pt_record(step,target_tick,pending.is_some(),pending.unwrap_or_default(),advanced).unwrap(){
                1=>sim.input(inputs.next().unwrap().event.clone()).map_err(|e|PlaytestError::InputRefused(diagnostic(6,&[step],&e.to_string(),"")))?,
                2=>{sim.step(1);advanced=true;},
                3=>{
                    recorder.observe(&sim).map_err(|e|PlaytestError::InitFailed(diagnostic(7,&[],&format!("{:?}",e.refusal()),"")))?;
                    step+=1;
                    advanced=false;
                }
                4=>break,
                _=>unreachable!()
            }
        }''')
    code=code.replace('self.decode_capsule(bytes)?','self.decode_capsule(bytes,false)?',1)
    code=splice(code,'            let capsule = self.decode_capsule(bytes)?;', '            let report = self.run_capsule', '            let capsule=self.decode_capsule(bytes,true)?;')
    code=code.replace('fn decode_capsule(&self, bytes: &[u8])','fn decode_capsule(&self, bytes: &[u8],compare:bool)')
    code=code.replace('if capsule.header().identity != self.identity {','''let header=capsule.header();
        let start=header.start_tick.0;
        let end=capsule.end_tick().0;
        let status=pt::pt_capsule(header.identity.logic,header.identity.content,self.identity.logic,self.identity.content,capsule.crashed(),compare,start,end,self.max_step_budget).unwrap();
        if status==3{return Err(PlaytestError::BudgetExceeded{requested:end-start,limit:self.max_step_budget});}
        if status==1 {''').replace('if capsule.crashed() {','if status==2 {')
    code=code.replace('for tick in capsule.header().start_tick.0..capsule.end_tick().0 {','''let mut tick=capsule.header().start_tick.0;
        let end=capsule.end_tick().0;
        while pt::pt_replay(tick,end,replay.sim().tick().0,false).unwrap()==1 {''')
    code=code.replace('replay.sim().tick() == Tick(tick + 1)','pt::pt_replay(tick,end,replay.sim().tick().0,true).unwrap()==3')
    code=code.replace('        }\n        let (first_divergence_tick','            tick+=1;\n        }\n        let (first_divergence_tick')
    code=splice(code,'            report.detail = Some(match (input, state)', '        }\n        Ok(report)', '''            let flags=input.is_some() as u64 | ((state.is_some() as u64)<<1);
            report.detail=Some(diagnostic(0,&[flags],input.as_deref().unwrap_or_default(),state.as_deref().unwrap_or_default()));''')
    code=code.replace('if step_ticks > self.max_step_budget {','if pt::pt_held(step_ticks,self.max_step_budget,0,0,false).unwrap()==3 {')
    code=splice(code,'        let (mut sim, outcome, refusal, identity_changed) =', '        let candidate_save = sim.save();','''        let different=pt::pt_identity_changed(held_save,self.identity.logic,self.identity.content).unwrap();
        let (candidate,tag,why,changed)=match Sim::adopt_save::<G>(held_save,self.identity,None){
            Ok((sim,AdoptOutcome::Continued))=>(Some(sim),0,None,false),
            Ok((sim,AdoptOutcome::Restored(_)))=>(Some(sim),1,None,different),
            Ok((sim,AdoptOutcome::Restarted(s)))=>(Some(sim),2,Some(s),different),
            Err(e)=>(None,3,Some(e.reason),e.saved_identity.is_some() && different)
        };
        let status=pt::pt_reload(tag,changed).unwrap();
        let outcome=[ReloadOutcome::Continued,ReloadOutcome::Restored,ReloadOutcome::Restarted][(status&3) as usize];
        let identity_changed=status&4!=0;
        let refusal=if status&16!=0{why}else{None};
        let mut sim=if status&8!=0{
            Sim::load::<G>(&self.initial_save).map_err(|e|PlaytestError::InitFailed(diagnostic(15,&[],&e.to_string(),"")))?
        }else{candidate.unwrap()};
        let mut sent=0;
        loop{
            match pt::pt_held(step_ticks,self.max_step_budget,actions.len() as u64,sent as u64,sim.is_paused()).unwrap(){
                0=>break,
                1=>{
                    let _=sim.input(InputEvent{at:sim.tick(),player:Player(0),kind:InputKind::Pressed(actions[sent].clone())});
                    sent+=1;
                }
                2=>{sim.step(step_ticks);break;}
                _=>unreachable!()
            }
        }''')
    code=code.replace('let hash_matched = base_hash.map(|h| h == world_hash);','''let verdict=pt::pt_parity(base_hash.is_some(),base_hash.unwrap_or_default(),world_hash,true).unwrap();
            let hash_matched=[None,Some(false),Some(true)][(verdict&3) as usize];''').replace('if hash_matched == Some(true) {','if verdict&4==0 {')
    f.write_text(code)
    session.write_text(session.read_text().replace('pub(crate) use input::make_pointer;','').replace('InputEvent, Player, Policy','InputEvent, Policy'))
    f=src/'json/encode.rs'
    code=(here/'quote.rs').read_text()
    f.write_text((here/'render.rs').read_text().replace('#[cfg(not(stock))]','')
                 +(here/'format.rs').read_text()+(here/'envelope.rs').read_text()+code)
    f=src/'session/input.rs'
    code=splice(f.read_text(),'    fn held_actions_for_player','    /// Cancels every active',(here/'selection.rs').read_text())
    f.write_text(code.replace('use exact_game_data::OrderedSet;',''))
    f=src/'session/observe.rs'
    code=splice(f.read_text(),'        let mut held_actions', '        let checkpoints:', '        let held_actions=self.held(256);')
    code=splice(code,'                if let Some(ref want)', '                snap\n', '''                let wire=crate::actionability::pack(&snap,filter.max_entries.unwrap_or(usize::MAX),filter.owner.as_ref());
                let mut indices=vec![0;snap.seen.len()];
                let n=pt::pt_filter(&wire,filter.overlay_only,&mut indices).unwrap();
                snap.seen=indices[..n as usize].iter().map(|&i|snap.seen[i as usize].clone()).collect();''')
    code=code.replace('Game, InputKind, Tick','Game, Tick').replace('shared_sort_by, OrderedMap','OrderedMap')
    f.write_text(code)
    code=session.read_text()
    code=splice(code,'    total_ticks_run: u64,','\n}', '')
    code=code.replace('checkpoints: OrderedMap<String, CheckpointSlot<A>>,','checkpoints: Vec<CheckpointSlot<A>>,\n    directory: Vec<u8>,')
    code=code.replace('checkpoints: OrderedMap::new(),','checkpoints: Vec::new(),directory:Vec::new(),')
    code=splice(code,'        if self.checkpoints.get(&name).is_none()', '            return Err(PlaytestError::CheckpointLimitReached', '''        let mut directory=vec![0;self.directory.len()+name.len()+self.leases.len()+16];
        let mut info=[0;4];
        let status=pt::pt_save(&self.directory,name.as_bytes(),&self.leases,self.clock[0],self.max_checkpoints as u64,&mut directory,&mut info).unwrap();
        if status==1 {''')
    code=splice(code,'            total_ticks_run: self.clock[0]', '        Ok(tick)', '''        };
        assert_eq!(status,0);
        directory.truncate(usize::try_from(info[2]).unwrap());
        self.directory=directory;
        let i=info[0] as usize;
        if info[1]==1 {self.checkpoints[i]=slot;}else{self.checkpoints.insert(i,slot);}''')
    code=splice(code,'        let Some(slot) = self.checkpoints.get(', '        self.sim = slot.checkpoint.open();', '''        let mut info=[0;4];
        if !pt::pt_open(&self.directory,name.as_bytes(),&mut info).unwrap(){
            return Err(PlaytestError::UnknownCheckpoint(name.into()));
        }
        let slot=&self.checkpoints[info[0] as usize];''')
    session.write_text(code)
    f=src/'session/observe.rs'
    code=splice(f.read_text(),'        let checkpoints: Vec<String>', '        let plan=pt::pt_plan_channels', '''        let mut spans=vec![0;self.checkpoints.len()];
        let n=pt::pt_names(&self.directory,&mut spans).unwrap();
        let checkpoints=spans[..n as usize].iter().map(|&x|{
            String::from_utf8(self.directory[x as u32 as usize..(x>>32) as usize].to_vec()).unwrap()
        }).collect();''')
    f.write_text(code)
    f=src/'session/input.rs'
    code=f.read_text()
    for function,args in [
        ('press_leased','0,player,gid,&[action.into()],&[],[0.;2],0,None'),
        ('release_leased','1,player,gid,&[action.into()],&[],[0.;2],0,None'),
        ('tap_leased','4,player,gid,&[action.into()],&[],[0.;2],hold_ticks,None'),
        ('axis_leased','5,player,gid,&[name.into()],&[],value,0,None'),
        ('message_leased','6,player,gid,&[topic.into()],&[],[0.;2],0,Some(payload)')]:
        start=code.index('        let gid',code.index('    pub fn '+function+'('))
        end=code.index('\n    }',start)
        code=code[:start]+'        let gid=self.authorize_gesture(player,gesture_id)?;\n        self.scheduled('+args+')'+code[end:]
    code=splice(code,'        let at = self.sim.tick();\n        let events: Vec<InputEvent>', '        Ok(actions.len())', '''        self.scheduled(2,player,gid.as_deref(),&actions,&[],[0.;2],0,None)?;''')
    code=splice(code,'        let mut events = Vec::with_capacity(pointers.len()', '        Ok(ResetInputOutcome', '''        let retired_gesture=self.active_gesture(player).map(str::to_owned);
        self.scheduled(3,player,None,&actions,&pointers,[0.;2],0,None)?;''')
    code=code.replace('        let at = self.sim.tick();\n        let pointers:', '        let pointers:')
    begin=code.index('        let gid',code.index('    pub fn click_owner_leased('))
    end=code.index('    /// Enqueues a deterministic linear',begin)
    code=code[:begin]+"""        self.timed(6,player,view,[0.;2],[0.;2],hold_ticks,0,true,[0;2],0.,gesture_id,Some(target),2)
    }
"""+code[end:]
    code=splice(code,'    pub fn set_args(', '\n}',(here/'schedule.rs').read_text()+'''
    pub fn set_args(&mut self,args:&G::Args)->Result<(),PlaytestError>{
        self.scheduled(7,Player(0),None,&[],&[],[0.;2],0,Some(data::encode(args)))
    }''')
    f.write_text(code)
    code=splice(stdio.read_text(),'        let buffer = rasterize_geometry_id(', '    /// Exports the current simulation', (here/'pick.rs').read_text())
    stdio.write_text(code.replace('use exact_game_id_pass::rasterize_geometry_id;',''))
    code=splice(stdio.read_text(),'fn input_difference(', 'impl<G: Game', (here/'search.rs').read_text())
    code=splice(code,'        if let Some(diff) = first_divergence::<G>', '            report.matched = false;', '''        if let Some(diff)=search::<G>(&baseline,&candidate,self.identity)? {''')
    code=code.replace('crate::clock::field(&mut events,&exact_game_data::encode(e));','''let mut bytes=Vec::new();
            crate::wire::append(&mut bytes,false,crate::wire::event(e,None));
            crate::clock::field(&mut events,&bytes);''')
    # Keep only the external error and event Debug/Display implementations.
    code=splice(code,'                return Err(PlaytestError::InputRefused(format!(\n                    "{side}', '            }',
                '                return Err(PlaytestError::InputRefused(diagnostic(9,&[],side,&detail)));')
    code=splice(code,'            return Err(PlaytestError::InputRefused(format!(\n                "capsule identity', '        Ok(capsule)',
                """            return Err(PlaytestError::InputRefused(diagnostic(11,&[header.identity.logic,header.identity.content,self.identity.logic,self.identity.content],"","")));
        }
        if status==2 {
            return Err(PlaytestError::InputRefused(diagnostic(12,&[],"","")));
        }""")
    code=splice(code,'                    detail.push_str(&format!(', '                }',
                '                    detail.push_str(&diagnostic(14,&[hash,emitted,replay.sim().emitted_digest()],"",""));')
    for before,after in [
        ('format!("export_capsule reload failed: {e}")','diagnostic(4,&[],&e.to_string(),"")'),
        ('format!("recorder start failed: {:?}", e.refusal())','diagnostic(5,&[],&format!("{:?}",e.refusal()),"")'),
        ('format!("recorder finish failed: {:?}", e.refusal())','diagnostic(8,&[],&format!("{:?}",e.refusal()),"")'),
        ('format!("invalid capsule: {} {e}", e.code())','diagnostic(10,&[],e.code(),&e.to_string())'),
        ('format!("{} {e}", e.code())','diagnostic(13,&[],e.code(),&e.to_string())'),
        ('format!("{} {err}", err.code())','diagnostic(13,&[],err.code(),&err.to_string())'),
        ('"world state diverged past Section::Identity".to_string()','diagnostic(16,&[],"","")'),
        ('format!("diff load error: {e}")','diagnostic(17,&[],&e.to_string(),"")'),
    ]:
        assert before in code
        code=code.replace(before,after)
    stdio.write_text(code.replace('first_divergence, Capsule','Capsule'))
    code=session.read_text().replace('last_observed_facts: Option<(Tick, OrderedMap<String, FactValue>)>', 'last_observed_facts: Vec<u8>')
    code=code.replace('last_observed_facts: None','last_observed_facts: Vec::new()').replace('self.last_observed_facts = None;', 'self.last_observed_facts.clear();')
    session.write_text(code)
    f=src/'session/observe.rs'
    code=splice(f.read_text(),'            let delta = compute_facts_delta', '            Some(delta)', '            let delta=compute_facts_delta(&mut self.last_observed_facts,tick,&facts_map);')
    for ch,field in [('EVENTS','events'),('LOOKS','looks'),('AUDIO','audio'),
                     ('SCREENSHOT','capture'),('FACTS','facts'),('FACTS_DELTA','delta')]:
        code=code.replace('mask.contains(ObserveMask::'+ch+')','plan.'+field+'!=0')
    f.write_text(code)
    session.write_text(session.read_text().replace('AudioProbe, FactValue, FrameCapture','AudioProbe, FrameCapture'))
    # Store only the K provider state across callbacks.
    code=session.read_text()
    code=splice(code,'    looks_need_reset: bool,','    #[cfg(test)]','    sync_state:u32,')
    code=splice(code,'            looks_need_reset: true,','            #[cfg(test)]','            sync_state:pt::pt_sync(0,0).unwrap(),')
    code=code.replace('self.looks_need_reset = true;\n        self.looks_dirty = true;',
                      'self.sync_state=pt::pt_sync(0,0).unwrap();')
    session.write_text(code.replace('self.looks_dirty = true;', 'self.sync_state=pt::pt_sync(self.sync_state,1).unwrap();'))
    f=src/'session/observe.rs'
    code=f.read_text().replace('pt::pt_look_request(self.looks_need_reset,self.looks_dirty)','pt::pt_sync(self.sync_state,2)')
    code=code.replace('self.looks_need_reset = false;', '')
    f.write_text(code.replace('self.looks_dirty = false;', 'self.sync_state=pt::pt_sync(self.sync_state,3).unwrap();'))
