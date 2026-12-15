"""Replace methods in scratch only. Keep the original types and tests."""
from pathlib import Path
import re
from reference import copyif,workspace

def replace(code,name,body):
    start=code.index('{',code.index('fn '+name))
    end=code.index('\n    }',start)
    return code[:start+1]+'\n'+body+code[end:]

def state(code):
    code=replace(code,'next_index(','''        state_k::ce_next_index(self.forgotten,self.turns.len().try_into().unwrap()).unwrap()''')
    code=replace(code,'since(','''        let at=state_k::ce_since(self.forgotten,from,self.turns.len().try_into().unwrap()).unwrap();
        self.turns[at as usize..].to_vec()''')
    code=replace(code,'forget(','''        let n=u32::try_from(self.turns.len()).unwrap();
        let m=u32::try_from(self.refused.len()).unwrap();
        let mut turns:Vec<u32>=(1..=n).collect();
        let mut reasons:Vec<u32>=(1..=m).collect();
        let mut ids:Vec<_>=self.refused.iter().map(|r|r.0).collect();
        let mut dropped=vec![0;n as usize];
        let mut released=vec![0;m as usize];
        let mut h=[self.forgotten,n as u64,m as u64];
        let status=state_k::ce_state_forget_log(before,&mut h,&mut turns,&mut reasons,&mut ids,&mut dropped,&mut released).unwrap();
        assert_eq!(status,0);
        self.turns.drain(..n as usize-h[1] as usize);
        self.refused.drain(..m as usize-h[2] as usize);
        self.forgotten=h[0];
        release_room(&mut self.turns);
        release_room(&mut self.refused);
        self.forgotten''')
    code=replace(code,'reason(','''        let ids:Vec<_>=self.refused.iter().map(|r|r.0).collect();
        let index=state_k::ce_reason(&ids,turn).unwrap();
        Some(&self.refused[index.checked_sub(1)? as usize].1)''')
    code=replace(code,'delta_allowed(','''        #[cfg(test)]
        let full=seed==Seed::FullProjection;
        #[cfg(not(test))]
        let full=false;
        #[cfg(exact_native)]
        let flags=(self.sites.snap,self.sites.reorder);
        #[cfg(not(exact_native))]
        let flags=(false,false);
        state_k::ce_delta_allowed(allowed,full,flags.0,flags.1,self.status.recovering()).unwrap()''')
    for group in ['WindowState','HostConfig']:
        a=code.index('impl '+group+' {')
        b=code.index('\n}',a)+2
        code=code[:a]+code[b:]
    code+='\n'+Path('oracle/adapter/settings.rs').read_text()
    code=replace(code,'reset(','''        let mut r=[(!self.refusals.is_empty()) as u32,self.keep_finished.get() as u32,
            self.settled.get() as u32,self.ticket_visits.get() as u32,0];
        assert_eq!(state_k::ce_state_reset(&mut r).unwrap(),0);
        if r[4]!=0 {self.refusals.clear();}
        self.settled.set(r[2] as usize);''')
    code=replace(code,'is_active_modal_slot(','''        let node=self.numbers.held(slot);
        let mut sides=Vec::new();
        if let Some(last)=self.last.as_ref(){
            for (e,_) in last.tables.sides.entries.values(){
                sides.extend([e.node as u64,e.modal_group as u64,e.presentation as u64]);
            }
        }
        let key=reader.and_then(|r|r.get(slot)).and_then(|r|
             r.properties.owned(exact_core::scene_delta::StringProperty::NavigationKey).ok().flatten());
        let mut entries=Vec::new();
        for (id,(e,_)) in &self.entries.rows {
            entries.extend([*id,e.modal_group as u64,e.presentation as u64]);
        }
        state_k::ce_is_active_modal_slot(node.is_some(),node.unwrap_or_default() as u64,&sides,
            key.as_deref().unwrap_or_default().as_bytes(),&entries,exact_scene::Presentation::Sheet as u64).unwrap()''')
    code=replace(code,'slot_disabled(','''        let flag=exact_core_plan::vocab::PropId::Disabled as u16;
        let f=reader.get(slot).map_or(0,|r|1|(((r.properties.flag(flag)==Some(true)) as u8)<<3));
        state_k::ce_slot_disabled(SELECT,0,&[f]).unwrap()''')
    code=replace(code,'slot_inert(','''        let flag=exact_core_plan::vocab::PropId::Inert as u16;
        let mut id=slot;
        loop {
            let row=reader.get(id);
            let parent=row.as_ref().and_then(|r|r.layout.and_then(|l|l.parent));
            let inert=row.as_ref().is_some_and(|r|r.properties.flag(flag)==Some(true));
            match state_k::ce_state_ancestor(SELECT,row.is_some(),inert,
                    self.is_active_modal_slot(Some(reader),id),parent.is_some()).unwrap() {
                0=>return false,
                1=>return true,
                2=>id=parent.unwrap(),
                _=>unreachable!(),
            }
        }''')
    code=code.replace('        release_room(&mut self.', '        state_release_room(&mut self.')
    code=replace(code,'action_refusal(','''        let reason=self.reason(turn)?;
        let tag=match reason {refusal::Reason::Named(_)=>0,refusal::Reason::Message(_)=>1,refusal::Reason::Action(_)=>2};
        if state_k::ce_state_diagnostic(true,tag,1).unwrap()==0{return None;}
        let refusal::Reason::Action(action)=reason else {unreachable!()};
        Some(action)''')
    code=replace(code,'resize_refusal(','''        let slot=state_k::ce_state_diagnostic(false,0,self.resize_refused.is_some() as u32).unwrap();
        self.resize_refused.filter(|_|slot!=0).map(layout_refusal)''')
    a=code.index('        Self {',code.index('fn new(scene:'))
    code=code[:a]+'''        let mut row=[0;15];
        assert_eq!(state_k::ce_state_publication(1,generation,1,&mut row).unwrap(),0);
        assert_eq!((row[0],row[2],&row[3..]),(1,1,&[0;12][..]));
        let generation=row[1] as u32;
'''+code[a:]
    a=code.index('        let change = based')
    b=code.index('        let keyed',a)
    code=code[:a]+'''        let change=match state_k::ce_state_projection_request(based,EDITS).unwrap(){
            0=>None,
            1=>core.pending_updates().map(|updated|exact_core::scene_delta::PendingChange{updated,..Default::default()}),
            2=>core.pending_change(),
            _=>unreachable!()
        };
'''+code[b:]
    a=code.index('        let keyed = |row:')
    b=code.index('        let stacking = ',a)
    code=code[:a]+'''        let mut flags=Vec::new();
        let mut shape=[false;3];
        if let Some(c)=change.as_ref(){
            shape=[!c.created.is_empty(),!c.removed.is_empty(),!c.parents.is_empty()];
            for row in &c.updated {
                let id=row.properties.string(exact_core::scene_delta::StringProperty::Id).is_some();
                let nav=publication::navigates(row);
                let held=numbers.held(row.id).is_some_and(|n|self.last.as_ref().is_some_and(|p|p.keyed.holds(n)));
                flags.push(id as u8|((nav as u8)<<2)|((held as u8)<<4));
            }
        }
        let kind=state_k::ce_pending_projection(based,EDITS,change.is_some(),shape[0],shape[1],shape[2],
            self.status.routed(),self.sites.back_guards,!self.entries.rows.is_empty(),self.last.is_some(),&flags).unwrap();
        let structural=kind>=2;
'''+code[b:].replace('if structural =>','if kind==3 =>',1)
    return code

def clock(code):
    code=code.replace('use exact_core_plan::MAX_CLOCK;', '')
    code=code.replace('pub(super) struct ClockArm {','pub(super) struct ClockArm {\n    request:[u64;5],')
    code+='\n'+Path('oracle/adapter/clock.rs').read_text()
    code=code.replace('if (floor..=MAX_CLOCK).contains(&sample) {\n        sample\n    } else {\n        floor\n    }','state_k::ce_clamp_clock(sample,floor).unwrap()')
    code+="\nfn order_id(order:PostedOrder)->u32 {match order {PostedOrder::Arrival=>0,PostedOrder::Worker(_)=>1,PostedOrder::Untimed=>2,PostedOrder::Replay=>3}}\n"
    for name,body in CLOCK.items():
        code=replace(code,name,body)
    return code

def install(rust,tmp):
    root=workspace(rust,tmp/'reference')
    package=root/'engine/core-engine'
    src=package/'src'
    dep=package/'state-k'
    dep.mkdir(exist_ok=True)
    (dep/'Cargo.toml').write_text('[package]\nname="state-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    copyif(tmp/'state_k.rs',dep/'lib.rs')
    (dep/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("CE_STATE_ABI"));println!("cargo:rustc-link-lib=static=state_k");println!("cargo:rerun-if-changed={}/libstate_k.a",env!("CE_STATE_ABI"));}')
    m=package/'Cargo.toml'
    # Project the dependency enums without using Rust Debug as a formatter.
    manifest=m.read_text().replace('"dep:exact-core-eval", ', '').replace('exact-core-eval = { path = "../core-eval", optional = true }','exact-core-eval = { path = "../core-eval" }')
    m.write_text(manifest.replace('[dependencies]','[dependencies]\nstate-k={path="state-k"}\nexact-core-regions={path="../core-regions"}',1))
    lock=root/'Cargo.lock'
    data=lock.read_text()
    at=data.index('dependencies = [',data.index('name = "exact-core-engine"'))+len('dependencies = [')
    lock.write_text(data[:at]+'\n "state-k",'+data[at:]+'\n[[package]]\nname = "state-k"\nversion = "0.1.0"\n')
    for name in ['journal','refusal']:
        copyif(Path('oracle/adapter/'+name+'.rs'),src/(name+'.rs'))
    for name,module in [('journal','values'),('refusal','fault')]:
        copyif(Path('oracle/adapter/'+module+'.rs'),src/name/(module+'.rs'))
    for name,change in [('state',state),('clock_arm',clock)]:
        path=src/(name+'.rs')
        path.write_text(change(path.read_text()))
    return root

CLOCK={
'lease(':'''        self.transition(2,true,false,false)[5]''',
'commit_arrival(':'''        let bits=state_k::ce_state_max_arrival(self.last_arrival.map_or(0,|x|!x.to_bits()),arrival.map_or(0,|a|!a.ms().to_bits())).unwrap();
        self.last_arrival=(bits!=0).then(||f64::from_bits(!bits));''',
'set_captured_mode(':'''        self.receiver.captured=self.timing.arm.transition(4,clock,shown,self.receiver.captured)[4]!=0;''',
'clock_selected(':'''        state_k::ce_clock_selected(self.timing.arm.selected,self.timing.clock.is_some()).unwrap()''',
'turns_from_mut(':'''        let start=state_k::ce_since(self.log.forgotten,from,self.log.turns.len().try_into().unwrap()).unwrap();
        &mut self.log.turns[start as usize..]''',
'refuses_raw_clock(':'''        state_k::ce_refuses_raw_clock(self.timing.arm.mode as u8,self.timing.arm.selected,self.timing.clock.is_some(),matches!(event,Event::Clock{..})).unwrap()''',
'capture_arm(':'''        if self.timing.arm.transition(5,false,false,false)[5]==0{return None;}
        self.internal_arm()''',
'check_wake(':'''        let status=self.receiver.epoch.check_construction(self.view.scene.session(),&arm.construction,|_|true).err().unwrap_or(Verdict::Accepted);
        let now=self.session.as_ref().map(Session::now);
        let code=state_k::ce_state_wake_status(self.timing.arm.mode as u8,status as u32,arm.owner,self.timing.arm.owner().unwrap_or_default(),now.is_some(),now.unwrap_or_default(),arm.time.at_ms,end).unwrap();
        if code==0 {Ok(())} else {Err(Verdict::ALL[code as usize])}''',
'post_at(':'''        if !state_k::ce_state_armed_mode(self.timing.arm.mode as u8).unwrap(){return Verdict::AppRefused;}
        self.sync_auth_fence();
        let v=state_k::ce_post_at(self.timing.arm.mode as u8,at_ms,self.clock_floor(),self.refuse_posted(&event).unwrap_or(Verdict::Accepted) as u32,self.queue.len() as u32).unwrap();
        if v!=Verdict::Queued as u32{return Verdict::ALL[v as usize];}
        self.push_input(event,false,false,Some(Arrival::try_from(at_ms).unwrap()),PostedOrder::Arrival)''',
'post_shown_at(':'''        let v=state_k::ce_post_shown_at(self.timing.arm.mode as u8,at_ms,self.clock_floor()).unwrap();
        if v!=0{return Verdict::ALL[v as usize];}
        self.queue_shown(identity,revision,generation,input.into(),Some(Arrival::try_from(at_ms).unwrap()))''',
'replay_event(':'''        let mut captured=0;
        let v=state_k::ce_replay_event(self.queue.len() as u32,matches!(event,Event::Shown{..}),&mut captured).unwrap();
        if v!=Verdict::Queued as u32 {return Verdict::ALL[v as usize];}
        let posted=self.push_input(event,false,captured!=0,arrival,PostedOrder::Replay);
        if posted==Verdict::Queued {self.run()} else {posted}''',
'replay_clock_step(':'''        let code=state_k::ce_replay_clock_step(self.timing.clock.is_some(),self.view.scene.session(),firing.arm.construction.session,self.session.is_some(),firing.step.is_some(),firing.arrival.map_or(0,|x|!x.ms().to_bits())).unwrap();
        if code!=0 {return Verdict::ALL[code as usize];}
        self.replay_single_clock_step(firing,firing.step.unwrap())''',
'post_worker_input(':'''        self.sync_auth_fence();
        let mut p=[0;5];
        let v=state_k::ce_post_worker_input(self.queue.len() as u32,self.refuse_posted(&event).unwrap_or(Verdict::Accepted) as u32,self.timing.clock.is_some(),self.clock_floor(),stamp.map_or(0,|x|!x.ms().to_bits()),&mut p).unwrap();
        if v==Verdict::QueueFull as u32{return Err(event);}
        if v!=Verdict::Queued as u32{return Ok(Verdict::ALL[v as usize]);}
        let order=[PostedOrder::Arrival,PostedOrder::Worker(f64::from_bits(p[2])),PostedOrder::Untimed][p[1] as usize];
        let arrival=if order==PostedOrder::Arrival {stamp} else {(p[0]!=0).then(||Arrival::try_from(f64::from_bits(!p[0])).unwrap())};
        Ok(self.push_input(event,false,false,arrival,order))''',
'finish_timed_arrival(':'''        let sample=self.timing.arm.turn_sample.take();
        let by=state_k::ce_finish_timed_arrival(committed,self.session.is_some(),sample.map_or(0,|t|!t.to_bits()),self.session.as_ref().map_or(0.,Session::now)).unwrap();
        if let Some(s)=self.session.as_mut(){
            if by>0. {let _=s.advance(by);}
            s.set_change_key(None);
        }''',
}

CLOCK.update({
'push_input(':'''        let policy=state_k::ce_state_stamp(self.queue.len() as u32,arrival.is_some(),
            order_id(order),matches!(event,Event::Clock{..}),self.timing.clock.is_some(),
            self.timing.arm.uncaptured_live,self.timing.arm.selected,
            DATA && self.links.data.is_some_and(|links|links.has_schedule()),
            self.timing.arm.last_arrival.is_some() || self.queue.iter().any(|q|q.arrival.is_some())).unwrap();
        if policy==4 {return Verdict::QueueFull;}
        #[cfg(exact_native)]
        let secure=_secure || self.secure(&event);
        let mut arrival_ms=None;
        if policy==2 {arrival_ms=self.state_sample(2,false,0);}
        if policy==1 || policy==3 {
            let sample=if policy==1 {self.read_live_now().unwrap()} else {0.};
            let bits=state_k::ce_state_stamp_value(policy,sample,self.session.as_ref().map_or(0.,Session::now),self.clock_floor()).unwrap();
            arrival=Arrival::try_from(f64::from_bits(!bits)).ok();
        }
        #[cfg(not(exact_native))]
        let secure=false;
        let mut q=state_queue(self.queue.len());
        let worker=match order{PostedOrder::Worker(ms)=>ms.to_bits(),_=>0};
        let v=state_k::ce_state_enqueue(&mut q,arrival_ms.map_or(0,f64::to_bits),arrival_ms.is_some(),secure,captured,
            arrival.map_or(0,|x|!x.ms().to_bits()),arrival.and_then(|x|x.observed_ms()).map_or(0,|x|!x.to_bits()),order_id(order),worker).unwrap();
        if v!=Verdict::Queued as u32{return Verdict::ALL[v as usize];}
        let p=3+self.queue.len()*10;
        assert_eq!(q[p+1],self.queue.len() as u64+1);
        self.queue.push_back(QueuedInput{arrival_ms:(q[p+2]!=0).then(||f64::from_bits(q[p])),event,
            #[cfg(exact_native)] secure:q[p+3]!=0,captured:q[p+4]!=0,wake:None,arrival,
            order:[PostedOrder::Arrival,PostedOrder::Worker(f64::from_bits(q[p+9])),PostedOrder::Untimed,PostedOrder::Replay][(q[p+8]>>32) as usize]});
        Verdict::ALL[v as usize]''',
'refuse_posted(':'''        let shown=matches!(event,Event::Shown{..});
        #[cfg(exact_native)]
        let shown=shown || matches!(event,Event::Native{..});
        #[cfg(exact_native)]
        let submit=(self.view.sites.submit,matches!(event,Event::Submit{..}));
        #[cfg(not(exact_native))]
        let submit=(false,false);
        let code=state_k::ce_refuse_posted(self.receiver.captured,shown,submit.0,submit.1,
            self.refuses_raw_clock(event),0).unwrap();
        if code==0 {self.refused_at_posting(event)} else {Some(Verdict::ALL[code as usize])}''',
'fire_deadline(':'''        if let Err(v)=self.check_wake(&arm,end){return v;}
        let arrival=Arrival::try_from(end).ok();
        let before=self.recorded();
        let (verdict,halted)=self.clock_due_armed(&arm,end,arrival);
        self.timing.arm.retire();
        let step=state_k::ce_fire_deadline(self.timing.clock.is_some(),halted,self.recorded()!=before,end,
            self.session.as_ref().map_or(0.,Session::now)).unwrap();
        if step!=0 {
            let s=self.session.as_mut().unwrap();
            let by_ms=f64::from_bits(!step);
            let _=s.advance(by_ms);
            let firing=ClockFiring{arm,now_ms:s.now(),step:Some(ClockStep{scheduled_ms:None,by_ms}),live:None,arrival};
            self.record_with_arrival(Cause::ClockFired(Box::new(firing)),Verdict::Accepted,Vec::new(),arrival);
        }
        verdict''',
'settle_timed_arrival(':'''        let mut plan=[0;5];
        let sample=self.state_sample(3,arrival.is_some(),order_id(order));
        let worker=match order {PostedOrder::Worker(ms)=>ms,_=>0.};
        let code=state_k::ce_settle_timed_arrival(arrival.map_or(0,|a|!a.ms().to_bits()),
            arrival.and_then(|a|a.observed_ms()).map_or(0,|v|!v.to_bits()),order_id(order),worker,sample.is_some(),
            self.session.is_some(),sample.unwrap_or_default(),self.session.as_ref().map_or(0.,Session::now),&mut plan).unwrap();
        if code!=0 {return Verdict::ALL[code as usize];}
        if plan[0]!=0 {let _=self.session.as_mut().unwrap().advance(f64::from_bits(plan[0]));}
        if plan[2]!=0 {*arrival=Some(arrival.unwrap().with_observation(f64::from_bits(!plan[2])).unwrap());}
        let mut verdict=Verdict::Accepted;
        if plan[3]!=0 {
            let d=self.issued_deadline();
            if state_k::ce_state_drive_due(plan[3],d.is_some(),d.map_or(0.,|d|d.at_ms)).unwrap() {
                if let Some(arm)=self.internal_arm(){
                    verdict=self.drive_due_with_live(f64::from_bits(!plan[3]),Some((&arm,*arrival)),Some(f64::from_bits(!plan[4]))).0;
                    self.timing.arm.retire();
                }
            }
        }
        if plan[1]!=0 {
            if let Some(s)=self.session.as_mut(){s.set_change_key(Some(f64::from_bits(!plan[1])));}
        }
        if plan[4]!=0 {self.timing.arm.turn_sample=Some(f64::from_bits(!plan[4]));}
        verdict''',
})

# Keep payloads in their owning Rust types while K moves their indices
# and attaches relative, wrapping fence keys.
CLOCK.update({
'take_posted(':'''        let mut queue=[0u64;211];
        let mut batch=[0u64;211];
        queue[0]=self.queue.len() as u64;
        for i in 0..self.queue.len(){queue[4+i*10]=i as u64+1;}
        #[cfg(exact_back_fence_active)]
        let (base,epoch)={
            queue[1]=self.back_fences.1.len() as u64;
            for (row,(index,target)) in queue[163..].chunks_exact_mut(3).zip(&self.back_fences.1){
                row.copy_from_slice(&[*index,target.is_some() as u64,target.unwrap_or(0)]);
            }
            (self.back_fences.0,self.window.seen_auth_epoch)
        };
        #[cfg(not(exact_back_fence_active))]
        let (base,epoch)=(0,0);
        let v=state_k::ce_take_posted(&mut queue,&mut batch,base,epoch).unwrap();
        if v!=0 {return Err(Verdict::ALL[v as usize]);}
        #[cfg(exact_back_fence_active)]
        self.back_fences.1.clear();
        let items=(0..batch[0] as usize).map(|i|{
            assert_eq!(batch[4+i*10],i as u64+1);
            self.queue.pop_front().unwrap()
        }).collect();
        Ok(PostedInputs{
            items,
            #[cfg(exact_back_fence_active)]
            fences:batch[163..].chunks_exact(3).take(batch[1] as usize)
                .map(|r|(r[0] as usize,(r[1]!=0).then_some(r[2]))).collect(),
            #[cfg(exact_back_fence_active)]
            auth_epoch:batch[2],
        })''',
'restore_posted(':'''        let mut queue=[0u64;211];
        let mut batch=[0u64;211];
        batch[0]=inputs.items.len() as u64;
        for i in 0..inputs.items.len(){batch[4+i*10]=i as u64+1;}
        #[cfg(exact_back_fence_active)]
        let (base,epoch)={
            self.sync_auth_fence();
            batch[1]=inputs.fences.len() as u64;
            batch[2]=inputs.auth_epoch;
            for (row,(index,target)) in batch[163..].chunks_exact_mut(3).zip(inputs.fences){
                row.copy_from_slice(&[index as u64,target.is_some() as u64,target.unwrap_or(0)]);
            }
            (self.back_fences.0,self.window.seen_auth_epoch)
        };
        #[cfg(not(exact_back_fence_active))]
        let (base,epoch)=(0,0);
        queue[0]=self.queue.len() as u64;
        let v=state_k::ce_restore_posted(&mut queue,&mut batch,base,epoch,cfg!(exact_back_fence_active)).unwrap();
        if v!=0 {return Err(Verdict::ALL[v as usize]);}
        self.queue.extend(inputs.items.into_iter().enumerate().take(queue[0] as usize).map(|(i,x)|{
            assert_eq!(queue[4+i*10],i as u64+1);
            x
        }));
        #[cfg(exact_back_fence_active)]
        {
            self.back_fences.1.clear();
            self.back_fences.1.extend(queue[163..].chunks_exact(3).take(queue[1] as usize)
                .map(|r|(r[0],(r[1]!=0).then_some(r[2]))));
        }
        Ok(())''',
'clock_floor(':'''        let mut q=state_queue(self.queue.len());
        let mut rows=q[3..].chunks_exact_mut(10);
        for item in &self.queue {
            rows.next().unwrap()[6]=item.arrival.map_or(0,|a|!a.ms().to_bits());
        }
        state_k::ce_state_floor(self.session.as_ref().map_or(0.,Session::now),
            self.timing.arm.last_arrival.map_or(0,|a|!a.to_bits()),&q).unwrap()''',
})

CLOCK['len(']='''        state_k::ce_posted_inputs_len(&state_queue(self.items.len())).unwrap() as usize'''

CLOCK['is_empty(']='''        state_k::ce_posted_inputs_is_empty(&state_queue(self.items.len())).unwrap()'''

CLOCK['posted_len(']='''        state_k::ce_posted_len(&state_queue(self.queue.len())).unwrap() as usize'''

CLOCK['posted_is_empty(']='''        state_k::ce_posted_is_empty(&state_queue(self.queue.len())).unwrap()'''

CLOCK['retire(']='''        self.transition(1,false,false,false);'''

CLOCK['owner(']='''        let mut r=self.fields(false);
        assert_eq!(state_k::ce_state_arm_change(&mut r,0,false,false).unwrap(),0);
        (r[5]!=0).then_some(r[5])'''

CLOCK['set_plain_clock(']='''        self.timing.arm.transition(3,false,false,false);'''

CLOCK['internal_arm(']='''        let time=self.issued_deadline();
        let owner=self.timing.arm.transition(2,time.is_some(),false,false)[5];
        time.map(|time| ArmedDeadline{time,construction:self.receiver.epoch.construction(self.view.scene.session()),owner})'''

CLOCK['queued_wake_owner(']='''        let mut q=state_queue(self.queue.len());
        if let Some((arm,_))=self.queue.front().and_then(|item|item.wake){
            q[8]=1;
            q[12]=arm.owner;
        }
        let id=state_k::ce_queued_wake_owner(&q).unwrap();
        (id!=0).then_some(id)'''

CLOCK['install_before_open_clock(']='''        self.bind_source(None);'''

CLOCK['lend_clock(']='''        self.bind_source(Some(clock));
        Verdict::Accepted'''

CLOCK['read_live_now(']='''        self.state_sample(1,false,0)'''

CLOCK['queue_deadline(']='''        let mut q=state_queue(self.queue.len());
        let status=self.check_wake(&arm,now_ms).err().unwrap_or(Verdict::Accepted);
        let v=state_k::ce_queue_deadline(&mut q,status as u32,1,1,arm.owner,now_ms).unwrap();
        if v!=Verdict::Queued as u32{return Verdict::ALL[v as usize];}
        let p=3+self.queue.len()*10;
        self.queue.push_back(QueuedInput{
            arrival_ms:None, event:Event::Clock{by_ms:None},
            #[cfg(exact_native)] secure:q[p+3]!=0,
            captured:q[p+4]!=0,
            wake:(q[p+5]!=0).then_some((arm,now_ms)),
            arrival:Arrival::try_from(f64::from_bits(!q[p+6])).ok(),order:PostedOrder::Arrival});
        Verdict::Queued'''
