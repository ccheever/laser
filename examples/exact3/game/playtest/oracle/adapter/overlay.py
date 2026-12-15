from pathlib import Path
import shutil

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
    f.write_text(f.read_text().split("use exact_game_data")[0]+(here/'parse.rs').read_text())
    session=src/'session.rs'
    code=session.read_text()
    def splice(code,begin,end,body):
        i=code.index(begin)
        j=code.index(end,i+len(begin))
        return code[:i]+body+'\n'+code[j:]
    code=splice(code,'#[derive(Clone, Debug, PartialEq, Eq)]\nstruct GestureLease','/// A checkpoint','')
    code=splice(code,'    pub fn active_gesture(','    pub fn sim(','')
    code=splice(code,'    active_pointers:','\n}', '    leases: Vec<u8>,')
    code=splice(code,'    pub(crate) active_pointers:', '    look_provider:', '    leases: Vec<u8>,')
    code=splice(code,'            active_pointers: BTreeMap::new()', '            look_provider:', '            leases: Vec::new(),')
    code=splice(code,'            active_pointers: self.', '        };', '            leases: self.leases.clone(),')
    code=splice(code,'        self.active_pointers = slot.', '        self.events_ring.clear()', '        self.leases = slot.leases.clone();')
    session.write_text(code.replace('use std::collections::{BTreeMap, BTreeSet};',''))
    f=src/'session/input.rs'
    code=splice(f.read_text(),'    fn validate_gesture_id','    pub fn press(',(here/'input.rs').read_text())
    code=code.replace('ActivePointer, GestureLease,','ActivePointer,').replace(', MAX_RETIRED_GESTURES','').replace('use std::collections::BTreeSet;','')
    code=code.replace('self.record_action_hold(player, gid.as_deref(), &name);','self.commit_input(1,player,gid.as_deref(),name.as_bytes());')
    code=splice(code,'        self.release_action_hold','        Ok(())','        self.commit_input(2,player,gid.as_deref(),name.as_bytes());')
    code=splice(code,'        if let Some(lease) = self.active_gestures', '        Ok(actions.len())','        self.commit_input(3,player,gid.as_deref(),&[]);')
    code=splice(code,'        let pointers: Vec<','        let actions =','''        let pointers:Vec<_>=self.active_rows(3,player.0 as u32).into_iter().map(|i|{
        let (_,v,ap)=self.pointer_row(i); (v,ap)
        }).collect();''')
    code=splice(code,'        for (view, _) in &pointers', '        Ok(ResetInputOutcome','''        let retired_gesture=self.active_gesture(player).map(str::to_owned);
        self.commit_input(4,player,None,&[]);''')
    code=splice(code,'        match phase {','        Ok(())','''        self.pointer_state(player,gid.as_deref(),view,ActivePointer{pos_px:[x_px,y_px],view_size_px,scale},phase);''')
    f.write_text(code)
    f=src/'gestures.rs'
    f.write_text(splice(f.read_text(),'            self.active_pointers.insert(', '        }\n        Ok(())',
        '            self.pointer_state(player,gid,view,ActivePointer{pos_px:to,view_size_px:size,scale},PointerPhase::Down);'))
    f=src/'session/observe.rs'
    f.write_text(splice(f.read_text(),'        let active_gestures:', '        Observation {','''        let active_gestures=self.active_rows(1,256).into_iter().map(|i|{
            let p=self.leases[i as usize+1];
            (p,self.active_gesture(exact_game_core::Player(p)).unwrap().to_owned())
        }).collect();
        let active_pointers=self.active_rows(3,256).into_iter().map(|i|{
            let (p,v,_)=self.pointer_row(i); (p,v.0)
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
    code=code.replace('events_ring: Vec<(Tick, String)>,','events_ring: Vec<Option<(Tick,String)>>,')
    code=code.replace('    dropped_events: u64,','')
    code=splice(code,'            total_ticks_run: 0,','            last_observed_facts:', '''            clock:[0;4],
            events_ring:vec![None; MAX_EVENTS_RETAINED],''')
    code=code.replace('total_ticks_run: self.total_ticks_run','total_ticks_run: self.clock[0]')
    code=code.replace('self.total_ticks_run = slot.total_ticks_run;', 'pt::pt_session(&mut self.clock,0,slot.total_ticks_run).unwrap();')
    code=code.replace('self.events_ring.clear();','self.events_ring.fill(None);').replace('self.dropped_events = 0;','')
    code=code.replace('if limit == 0 {','if !pt::pt_limit(limit as u64).unwrap() {')
    code=code.replace('self.checkpoints.get(&name).is_none() && self.checkpoints.len() >= self.max_checkpoints','!pt::pt_checkpoint(self.checkpoints.get(&name).is_some(),self.checkpoints.len() as u64,self.max_checkpoints as u64).unwrap()')
    code=code.replace('if self.sim.is_paused() {','let mut pin=[0;2];\n        let inputs: Vec<_> = self.input_log.iter().cloned().collect();\n        if !pt::pt_drive(self.sim.is_paused(),inputs.len() as u64,self.sim.tick().0,&mut pin).unwrap() {')
    code=code.replace('let inputs: Vec<_> = self.input_log.iter().cloned().collect();\n        let drive','let drive')
    code=code.replace('tick: self.sim.tick(),\n                input_cursor: inputs.len() as u64,','tick: Tick(pin[0]),\n                input_cursor: pin[1],')
    session.write_text(code)
    f=src/'session/observe.rs'
    code=f.read_text().split('fn eval_threshold(')[0]+(here/'delta.rs').read_text()
    code=code.replace('    Cmp, FactValue','    FactValue').replace('PlaytestError, StopOn, StopReason,','PlaytestError,')
    code=code.replace('if self.looks_need_reset {','let req=pt::pt_look_request(self.looks_need_reset,self.looks_dirty).unwrap();\n        if req==1 {')
    code=code.replace('else if self.looks_dirty {','else if req==2 {')
    code=splice(code,'        let need_facts =','        let mut facts_map','''        let mask=ObserveMask(pt::pt_channels(mask.0).unwrap());
        let need_facts=mask.0&128!=0;''')
    code=code.replace('total_ticks_run: self.total_ticks_run','total_ticks_run: self.clock[0]')
    code=splice(code,'        let (events, dropped_events)', '        let looks =', '''        let dropped_events=self.clock[3];
        let events=if mask.contains(ObserveMask::EVENTS){
            let mut result=Vec::new();
            loop{
                let i=pt::pt_session(&mut self.clock,3,0).unwrap();
                if i==u32::MAX{break;}
                result.push(self.events_ring[i as usize].take().unwrap());
            }
            Some(result)
        }else{None};''')
    f.write_text(code)
    for f in [src/'clock.rs',src/'actionability.rs']:
        f.write_text(f.read_text().replace('#[cfg(not(stock))]',''))
    f=src/'types.rs'
    code=splice(f.read_text(),'    pub fn default_phase','/// Deterministic semantic',(here/'errors.rs').read_text())
    f.write_text(code)
    f=src/'json.rs'
    code=f.read_text().replace('line.len() > MAX_JSON_LINE_BYTES','!pt::pt_accept_line(line.len() as u64).unwrap()')
    for domain,var,names in [
        (0,'op','observe step run_until input checkpoint restore export_drive export_save export_capsule replay_capsule verify_held_save pick_pixel batch'),
        (1,'kind','press release release_all reset_input tap axis pointer drag flick detent_drag longpress click_owner message')]:
        code=code.replace('match '+var+' {',f'match pt::pt_dispatch({domain},{var}.as_bytes()).unwrap() {{')
        for i,name in enumerate(names.split(),1):
            code=code.replace(f'        "{name}" =>',f'        {i} =>')
    code=code.replace('other => Err(', '_ => Err(').replace("op '{other}'","op '{op}'").replace("kind '{other}'","kind '{kind}'")
    code=code.replace('if mask.is_destructive()', 'if pt::pt_destructive(mask.0).unwrap()')
    code=splice(code,'                        if step_mutated {','                        results.push(format!("{{\\"ok\\":true', '''                        let status=pt::pt_batch(*mutated,step_mutated,true,stop_on_error,idx as u32).unwrap();
                        *mutated=status&1!=0;''')
    code=splice(code,'                        if step_mutated {','                            (ErrorPhase::Execute, true)', '''                        let status=pt::pt_batch(*mutated,step_mutated,false,stop_on_error,idx as u32).unwrap();
                        *mutated=status&1!=0;
                        if status&2!=0{
                            *failed_step=Some((status>>32) as usize-1);
                            return Err(e);
                        }
                        let (phase,may)=if status&4!=0 {''')
    code=code.replace("obj: &OrderedMap<String, Json>", "obj: Json").replace("use exact_game_data::OrderedMap;","")
    code=code.replace('val.as_obj()', 'val.root().as_obj()').replace('!matches!(v, Json::Null)','!v.is_null()')
    for key in ["mask","filter"]:
        code=code.replace(f'parse_{key}(obj.get(&"{key}".to_string()))',f'parse_{key}(obj)')
    f.write_text(code)
    f=src/'stdio.rs'
    code=splice(f.read_text(),'    let mut raw = Vec::new();','fn input_difference',(here/'stream.rs').read_text())
    code=splice(code,'    let index = a','    let describe =','''    let pack=|events:&[InputEvent]|{
        let mut bytes=Vec::new();
        for e in events {crate::clock::field(&mut bytes,&exact_game_data::encode(e));}
        bytes
    };
    let index=pt::pt_event_difference(&pack(a),&pack(b)).unwrap() as usize;''')
    code=splice(code,'        for step in 0..target_tick {','        let capsule = recorder.finish()', '''        let mut step=0;
        let mut advanced=false;
        loop {
            let pending=inputs.peek().map(|x|x.enqueue.0);
            match pt::pt_record(step,target_tick,pending.is_some(),pending.unwrap_or_default(),advanced).unwrap(){
                1=>sim.input(inputs.next().unwrap().event.clone()).map_err(|e|PlaytestError::InputRefused(format!("recording tick {step}: {e}")))?,
                2=>{sim.step(1);advanced=true;},
                3=>{
                    recorder.observe(&sim).map_err(|e|PlaytestError::InitFailed(format!("recorder observe failed: {:?}",e.refusal())))?;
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
    code=splice(code,'            report.detail = Some(match (input, state)', '        }\n        Ok(report)', '''            report.detail=Some(match pt::pt_detail(input.is_some(),state.is_some(),input.as_ref().map_or(0,|x|x.len() as u64),state.as_ref().map_or(0,|x|x.len() as u64)).unwrap(){
                1=>input.unwrap(),
                2=>state.unwrap(),
                3=>format!("{}. Saved {}",input.unwrap(),state.unwrap()),
                _=>"Recorded prefixes differ".into()
            });''')
    code=code.replace('if step_ticks > self.max_step_budget {','if pt::pt_held(step_ticks,self.max_step_budget,0,0,false).unwrap()==3 {')
    code=splice(code,'        let (mut sim, outcome, refusal, identity_changed) =', '        let candidate_save = sim.save();','''        let (candidate,tag,why,changed)=match Sim::adopt_save::<G>(held_save,self.identity,None){
            Ok((sim,AdoptOutcome::Continued))=>(Some(sim),0,None,false),
            Ok((sim,AdoptOutcome::Restored(_)))=>(Some(sim),1,None,Sim::identity_of(held_save).ok().is_some_and(|id|id!=self.identity)),
            Ok((sim,AdoptOutcome::Restarted(s)))=>(Some(sim),2,Some(s),Sim::identity_of(held_save).ok().is_some_and(|id|id!=self.identity)),
            Err(e)=>(None,3,Some(e.reason),e.identity_changed)
        };
        let status=pt::pt_reload(tag,changed).unwrap();
        let outcome=[ReloadOutcome::Continued,ReloadOutcome::Restored,ReloadOutcome::Restarted][(status&3) as usize];
        let identity_changed=status&4!=0;
        let refusal=if status&16!=0{why}else{None};
        let mut sim=if status&8!=0{
            Sim::load::<G>(&self.initial_save).map_err(|e|PlaytestError::InitFailed(format!("candidate restart failed: {e}")))?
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
    code=code.replace('if x >= w || y >= h {','if !pt::pt_pick(x,y,w,h).unwrap() {')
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
    code=splice(code,'        if !pt::pt_checkpoint(', '            return Err(PlaytestError::CheckpointLimitReached', '''        let mut directory=vec![0;self.directory.len()+name.len()+self.leases.len()+16];
        let mut info=[0;4];
        let status=pt::pt_save(&self.directory,name.as_bytes(),&self.leases,self.clock[0],self.max_checkpoints as u64,&mut directory,&mut info).unwrap();
        if status==1 {''')
    code=splice(code,'            total_ticks_run: self.clock[0]', '        Ok(tick)', '''        };
        assert_eq!(status,0);
        directory.truncate(info[2] as usize);
        self.directory=directory;
        let i=info[0] as usize;
        if info[1]==1 {self.checkpoints[i]=slot;}else{self.checkpoints.insert(i,slot);}''')
    code=splice(code,'        let Some(slot) = self.checkpoints.get(', '        self.sim = slot.checkpoint.open();', '''        let mut info=[0;4];
        if !pt::pt_open(&self.directory,name.as_bytes(),&mut info).unwrap(){
            return Err(PlaytestError::UnknownCheckpoint(name.into()));
        }
        let slot=&self.checkpoints[info[0] as usize];''')
    code=code.replace('slot.total_ticks_run','info[1]').replace('slot.leases.clone()', 'self.directory[info[2] as usize..info[3] as usize].to_vec()')
    session.write_text(code)
    f=src/'session/observe.rs'
    code=splice(f.read_text(),'        let checkpoints: Vec<String>', '        let mask=ObserveMask', '''        let mut spans=vec![0;self.checkpoints.len()];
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
    code=splice(code,'        let Some(info) = crate::actionability::resolve_owner_actionability', '    /// Enqueues a deterministic linear', '''        let point=crate::gestures::target(&snap,target)?;
        self.longpress_leased(player,view,point,hold_ticks,true,snap.view_size_px,snap.view_scale,gid.as_deref())?;
        Ok(point)
    }''')
    code=code.replace('if hold_ticks == 0 || hold_ticks > self.max_step_budget {','if !pt::pt_budget(hold_ticks,self.max_step_budget).unwrap() {')
    code=splice(code,'    pub fn set_args(', '\n}',(here/'schedule.rs').read_text()+'''
    pub fn set_args(&mut self,args:&G::Args)->Result<(),PlaytestError>{
        self.scheduled(7,Player(0),None,&[],&[],[0.;2],0,Some(data::encode(args)))
    }''')
    f.write_text(code)
    code=splice(stdio.read_text(),'        let buffer = rasterize_geometry_id(', '    /// Exports the current simulation', (here/'pick.rs').read_text())
    stdio.write_text(code.replace('use exact_game_id_pass::rasterize_geometry_id;',''))
    code=splice(stdio.read_text(),'fn input_difference(', '    let describe =', (here/'search.rs').read_text())
    code=splice(code,'        if let Some(diff) = first_divergence::<G>', '            report.matched = false;', '''        if let Some(diff)=search::<G>(&baseline,&candidate,self.identity)? {''')
    stdio.write_text(code.replace('first_divergence, Capsule','Capsule'))
