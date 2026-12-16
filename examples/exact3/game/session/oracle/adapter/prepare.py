"""Apply replacements in a private copy. Leave the reference and tests intact."""
from pathlib import Path
import shutil, sys

root, dest = map(Path, sys.argv[1:])
# The input provider has already constructed the disposable workspace.
assert (dest/'game/input/src/k.rs').is_file()
src=dest/'game/session/src'
def replace(file,old,new):
    path=src/file
    code=path.read_text()
    assert code.count(old)==1,old
    path.write_text(code.replace(old,new))

def module(name):
    path=src/(name+'.rs')
    code=path.read_text()
    path.write_text(Path('oracle/adapter',name+'.rs').read_text()+'\n'+code[code.index('#[cfg(test)]'):])

replace('lib.rs','mod clock;', 'use session_k::ffi;\nmod clock;')
module('clock')
shutil.copyfile('oracle/adapter/held.rs',src/'held.rs')
replace('lib.rs','let positive = |v: f32| v.is_finite() && v > 0.;\n        match positive(width) && positive(height) && positive(scale)',
        'match ffi::gs_size(width,height,scale).unwrap()')
replace('lib.rs','match self.seeded(Seed::Truncates) {\n            true => [size.width, size.height].map(|v| (v * scale) as u32),\n            false => view.size_pixels(),\n        }',
        'let _=view; [size.width,size.height].map(|v|ffi::gs_side(v,scale,self.seeded(Seed::Truncates)).unwrap())')
replace('lib.rs','pixels.iter().all(|p| (1..=MOST).contains(p))','ffi::gs_within(pixels[0],pixels[1]).unwrap()!=0')
# All other modules and private unit tests remain original.

def section(file,start,end,body):
    path=src/file
    code=path.read_text()
    a=code.index(start)
    b=code.index(end,a)
    path.write_text(code[:a]+body+code[b:])

section('settings.rs','const MAGIC:', '/// A bus volume','')
section('settings.rs','    pub fn set_volume','\n}\n\nimpl<V:',Path('oracle/adapter/settings.rs').read_text())
replace('lib.rs','use tape::contact;','')
shutil.copyfile('oracle/adapter/work.rs',src/'publications/work.rs')
section('deliver.rs','        let read = self.readers','        self.numbers.drain',"""
        self.first=crate::ffi::gs_first(self.first,self.next,&self.readers).unwrap();
        let cut=crate::ffi::gs_partition(&self.numbers,self.first).unwrap() as usize;
""")
section('deliver.rs','        let unowned = seeded!', '        Some(Unread',"""
        let plan=crate::ffi::gs_unread(&self.numbers,&self.readers,reader.index.try_into().unwrap(),
            self.first,Rc::ptr_eq(&reader.owner,&self.owner),seeded!(self, Seed::Unowned),
            seeded!(self, Seed::LostOnly)).unwrap();
        if plan.valid==0 {return None;}
        let(lost,entries,history)=(plan.lost,&self.held[plan.start as usize..],self.history);
""")
replace('deliver.rs','self.readers[reader.index] = self.next;',
        'assert!(crate::ffi::gs_ack(&mut self.readers,reader.index.try_into().unwrap(),self.next).unwrap());')

section('lib.rs','    fn advance_by(', '    /// What `f` reads',Path('oracle/adapter/advance.rs').read_text())
section('hosted/native.rs','    fn advance_by_timed(', '    fn sync_timed(','''
    fn advance_by_timed(&mut self,n:u64)->Result<u64,Refusal>{self.run_steps(n,Some((Self::sync_timed,Self::taped_timed)))}
''')
for method in ['sync_timed','taped_timed']:
    replace('hosted/native.rs','    fn '+method+'(', '    pub(crate) fn '+method+'(')
section('live.rs','            #[cfg(not(all(target_arch = "wasm32"', '            let draw = s.wanting();','''
            s.clock.fault();
            let d=crate::ffi::gs_live_due(&mut s.clock.state,now,s.staged,s.arriving,false).unwrap();
            if d.request==10 {return Err(reload::staged_advance_refused());}
            let (ticks,phase)=(d.ticks,f32::from_bits(d.phase));
            if d.request!=0 {s.advance_by(ticks)?;}
''')
section('live.rs','            if s.arriving {','        })\n    }','''
            s.clock.fault();
            let d=crate::ffi::gs_live_due(&mut s.clock.state,now,s.staged,s.arriving,true).unwrap();
            if d.request==1 {s.advance_by(0)?;}
            Ok((d.ticks,f32::from_bits(d.phase),d.request==1))
''')
replace('hosted/native.rs','use crate::{devices, panicked,','use crate::{panicked,')
section('devices.rs','fn units(', 'crate::refusal::refusals!', '''
fn units(points:f64,away:bool)->i32{crate::ffi::gs_units(points.to_bits(),away).unwrap()}
''')
section('devices.rs','        match event {\n            Pad::Joined(_) if joined', '        self.device(DeviceEvent::Pad(index, event))','''
        let tag=match event {Pad::Joined(_)=>1, Pad::Left=>2,_=>3};
        match crate::ffi::gs_host_pad(joined,tag).unwrap(){
            0=>return Ok(()),
            2=>self.device(DeviceEvent::Pad(index, Pad::Joined(Player(0))))?,
            1=>(),
            _=>unreachable!()
        }
''')
section('devices/data.rs','        let value = match axis {','        Self::Axis(axis, value)', '''
        let vertical=matches!(axis,GamepadAxis::LeftY|GamepadAxis::RightY);
        let value=f32::from_bits(crate::ffi::gs_pad_standard_axis(vertical,value.to_bits()).unwrap());
''')
section('devices/data.rs','pub(super) fn check(', '/// The digest',Path('oracle/adapter/resume.rs').read_text())
section('devices/travel.rs','#[derive(Default, Clone)]','#[derive(Default)]',Path('oracle/adapter/travel.rs').read_text())
path=src/'devices/travel.rs'
path.write_text(path.read_text().split('#[derive(Default)]')[0]+Path('oracle/adapter/wheel.rs').read_text())
replace('devices/travel.rs','if ticks == 0 {','if !crate::ffi::gs_device_advancing(ticks).unwrap() {')
# K's GsViewSlots owner (slots.lsrk) holds the whole multi-view index.
section('views.rs','#[derive(Default)]\nstruct ViewIndex {','impl<V: ViewStorage> Session<V> {',
        Path('oracle/adapter/views.rs').read_text())
replace('views.rs','    fn dirty_views(&self, epoch: u64) -> Option<&[usize]>;\n','''    /// The dirty list when every view settled at `epoch`. Storage that keeps
    /// its list outside Rust answers through `settled_at` and `any_dirty`.
    fn dirty_views(&self, _epoch: u64) -> Option<&[usize]> {
        None
    }
    fn settled_at(&self, epoch: u64) -> bool {
        self.dirty_views(epoch).is_some()
    }
    /// Whether `wants` accepts a dirty view, when every view settled at `epoch`.
    fn any_dirty(&self, epoch: u64, wants: &mut dyn FnMut(usize) -> bool) -> Option<bool> {
        self.dirty_views(epoch).map(|dirty| dirty.iter().any(|&at| wants(at)))
    }
''')
replace('views.rs','''                    index.0 = Some(Box::new(ViewIndex {
                        slots: HashMap::from([
                            (ViewKey::new(first.id()), 0),
                            (ViewKey::new(id), 1),
                        ]),
                        dirty_at: vec![None; 2],
                        ..ViewIndex::default()
                    }));''','''                    index.0 = Some(Box::new(ViewIndex::two(first.id(), id)));''')
replace('views.rs','''        match self
            .view_slots
            .indexed()
            .and_then(|index| index.0.as_deref())
            .and_then(|slots| slots.dirty_views(renderer.view_epoch()))
        {
            Some(dirty) => renderer.writing() || dirty.iter().any(|&at| wants(&self.views[at])),
            None => self.views.iter().any(wants),
        }''','''        let epoch = renderer.view_epoch();
        match self
            .view_slots
            .indexed()
            .and_then(|index| index.0.as_deref())
            .filter(|slots| slots.settled_at(epoch))
        {
            Some(slots) => {
                renderer.writing()
                    || slots.any_dirty(epoch, &mut |at| wants(&self.views[at])) == Some(true)
            }
            None => self.views.iter().any(wants),
        }''')
replace('views.rs','use std::collections::HashMap;\n','')
section('views.rs','    if [top, right, bottom, left]', '        Ok(())','''
    if crate::ffi::gs_safe(top,right,bottom,left).unwrap(){
''')
path=src/'origin.rs'
path.write_text(path.read_text().split('impl Origin {')[0]+Path('oracle/adapter/origin.rs').read_text())
section('arrive.rs','    let mut set = EncodingSet::RGBA8;', '    set\n}', '''
    let mask=crate::ffi::gs_encodings(caps.0).unwrap();
    let mut set=EncodingSet::EMPTY;
    for enc in [Encoding::Rgba8,Encoding::Astc4x4,Encoding::Astc8x8,Encoding::Bc7] {
        if mask&(1<<(enc as u32))!=0 {set=set.with(enc);}
    }
''')
path=src/'arrive.rs'
test='if a.written && (!renderer.writing() || copied)'
assert path.read_text().count(test)==2
path.write_text(path.read_text().replace(test,'if crate::ffi::gs_open(a.written,a.written && renderer.writing(),copied).unwrap()'))
replace('arrive.rs','[a.bound, BOUND][usize::from(ignored)]','crate::ffi::gs_bound(a.bound,ignored).unwrap()')
replace('hosted/native.rs','Format::Rgba8Unorm | Format::Bgra8Unorm => Ok(())','f if crate::ffi::gs_supported(f as u32).unwrap() => Ok(())')
section('lib.rs','    pub(crate) fn rebuild_inner(', '    /// The world, to read;',Path('oracle/adapter/rebuild.rs').read_text())
section('hosted/native.rs','        let rebuild = |renderer:', '    /// The world', '''        Ok(self.rebuild_inner(generation,Some(format))?)
    }

''')
with (src/'hosted/native.rs').open('a') as file:
    file.write('''
pub(crate) fn rebuild_for(renderer:&mut crate::Renderer,generation:u32,format:Format)->Result<(),Refusal>{
    renderer.rebuild_for(generation, format).map_err(rebuild_refused)
}
''')
(src/'hosted.rs').write_text('''
#[cfg(not(target_arch="wasm32"))]
mod native;
#[cfg(not(target_arch="wasm32"))]
pub(crate) use native::rebuild_for;
impl<V: crate::ViewStorage> crate::Session<V> {
    pub fn rebuild(&mut self,generation:u32)->Result<(),crate::Refusal>{
        self.rebuild_inner(generation,None)
    }
}
''')
shutil.copyfile('oracle/adapter/keys.rs',src/'keys.rs')
section('publications.rs','use crate::{Refusal, Session};','impl<V: crate::ViewStorage> Session<V>',Path('oracle/adapter/publications.rs').read_text())
section('tape.rs','        let holds = self.taped', '            let anchor = match slot','''
        let action=crate::ffi::gs_queue(p.phase==PointerPhase::Move,next,self.taped.is_some(),
            self.seeded(Seed::CoalesceOnlyTaped),self.supplied,self.seeded(Seed::FlushEveryContact)).unwrap();
        if action==1 {
''')
replace('tape.rs','if next && self.seeded(Seed::FlushEveryContact) {','if action==2 {')
replace('tape.rs','if queued.is_err() && !self.seeded(Seed::RefusedMoveDropped) {',
    'if crate::ffi::gs_retry(queued.is_err(),self.seeded(Seed::RefusedMoveDropped)).unwrap() {')
replace('tape.rs','if self.sim_mut().is_paused() && !self.seeded(Seed::CommitWhilePaused) {',
    'if !crate::ffi::gs_commit(self.sim_mut().is_paused(),self.seeded(Seed::CommitWhilePaused)).unwrap() {')
section('reload.rs','                let kind = match event.kind {','                s.queue(InputEvent {','''
                let (kind,kept)=match &event.kind{
                    InputKind::Pressed(name)=>(1,still_held.iter().any(|(p,a)|
                        crate::ffi::gs_kept(event.player.0 as u32,p.0 as u32,name.as_bytes(),a.as_bytes()).unwrap())),
                    InputKind::Axis(..)=>(2,false),
                    _=>(3,false)
                };
                let kind=match (crate::ffi::gs_reconcile(kind,kept).unwrap(),event.kind) {
                    (0,_)=>continue,
                    (1,InputKind::Pressed(name))=>InputKind::Released(name),
                    (2,InputKind::Axis(name,_))=>InputKind::Axis(name,[0.0;2]),
                    (3,other)=>match other.cancelled_pointer(){Some(p)=>p,None=>continue},
                    _=>unreachable!()
                };
''')
replace('refusal.rs','format!("{}: {}", r.code, r.sentence)','''
        let mut bytes=vec![0;r.code.len()+2+r.sentence.len()];
        let n=crate::ffi::gs_refusal(r.code.as_bytes(),r.sentence.as_bytes(),&mut bytes).unwrap();
        assert_eq!(n as usize,bytes.len());
        String::from_utf8(bytes).unwrap()''')
section('lib.rs','        #[cfg(debug_assertions)]\n        return self.seed == Some(_seed);','\n    }','''
        #[cfg(debug_assertions)]
        let active=self.seed.map_or(u32::MAX,|s|s as u32);
        #[cfg(not(debug_assertions))]
        let active=u32::MAX;
        ffi::gs_seeded(active,_seed as u32,cfg!(debug_assertions)).unwrap()''')
module('report')
# The two examples keep their original Game implementations, World views,
# interfaces, derives and assertions. Replace the portable state updates.
app='../examples/appkit/session.rs'
elapsed='../examples/elapsed_level.rs'
section(app,'        actor.x =','\n    }','''
        let both=session_k::ffi::gs_walk(actor.x,actor.coins,player.held("walk"),player.pressed("collect")).unwrap();
        actor.x=both as u32;
        actor.coins=(both>>32) as u32;''')
replace(app,'match code {\n        49 => "Space",\n        124 => "ArrowRight",','match session_k::ffi::gs_key(code.into()).unwrap(){\n        1=>"Space",\n        2=>"ArrowRight",')
section(elapsed,'        // The frame belongs','\n    }','''
        let mut state=session_k::ffi::GsLevel{
            elapsed:level.elapsed_ns,position:level.position,phase:level.phase as u32
        };
        let mut malformed=None;
        let rows:Vec<_>=input.messages().iter().flat_map(|msg|match msg.topic.as_str(){
            "elapsed"=>match msg.value::<u64>(){
                Ok(n)=>[1,n],
                err@Err(_)=>{malformed.get_or_insert(err); [7,0]}
            },
            "last-pickup"=>[2,0],"gate-open"=>[3,0],"enter-exit"=>[4,0],
            "next"=>[5,0],"restart"=>[6,0],_=>[0,0]
        }).collect();
        let mut splits=vec![0;rows.len()/2];
        let n=session_k::ffi::gs_tick(&mut state,&rows,&mut splits).unwrap();
        level.position=state.position;
        level.phase=[Phase::Playing,Phase::Reveal,Phase::Results][state.phase as usize];
        level.elapsed_ns=state.elapsed;
        match n {
            u32::MAX=>panic!("invalid level message buffer"),
            4294967294=>panic!("attempt to add with overflow"),
            4294967293=>{
                malformed.expect("missing elapsed decode result").unwrap();
                unreachable!()
            },
            _=>level.splits.extend_from_slice(&splits[..n as usize]),
        }''')
section(elapsed,'        if let Some(previous) = self.previous.replace(now_ns)', '        let (ticks, _) = self.clock.due','''
        let previous=self.previous.replace(now_ns);
        let next=session_k::ffi::gs_pending(self.pending_ns,previous.unwrap_or(0),now_ns,
            previous.is_some(),sim.world().resource::<Level>().phase==Phase::Playing).unwrap();
        self.pending_ns=match next.error{
            0=>next.value,
            1=>panic!("attempt to subtract with overflow"),
            _=>panic!("attempt to add with overflow"),
        };
''')

path=src/'settings.rs'
path.write_text(path.read_text().split('impl<V: crate::ViewStorage> Session<V>')[0]+Path('oracle/adapter/restore.rs').read_text())

section('devices/data.rs','impl Held {','pub(super) fn check(',Path('oracle/adapter/control.rs').read_text())
path=src/'devices/data.rs'
path.write_text(path.read_text().split('/// The digest resume data')[0]+Path('oracle/adapter/digest.rs').read_text())
replace('devices/data.rs','use exact_game_core::data::Hasher;','')
replace('devices/data.rs','use super::{KEYS, MOUSE};','')
replace('devices/data.rs','named_late, pad, pad_absent','named_late, pad_absent')
replace('devices/data.rs','AxisConfig, Bindings','Bindings')
section('deliver.rs','/// Holds confirmation','    /// Lets go what every reader',Path('oracle/adapter/deliver.rs').read_text()+'\nimpl Deliveries {\n')
replace('deliver.rs','if let (Some(q), Some(sim)) = (of(&mut s.queue), s.sim.as_mut()) {\n        q.deliver(sim);','''let queue=of(&mut s.queue);
    if ffi::gs_reader_request(queue.is_some(),s.sim.is_some(),false,false).unwrap()==1 {
        queue.unwrap().deliver(s.sim.as_mut().unwrap());''')
section('deliver.rs','    let q = of(&mut s.queue)?;', '    Some(())', '''    let queue=of(&mut s.queue);
    if ffi::gs_reader_request(queue.is_some(),s.sim.is_some(),true,false).unwrap()!=2{return None;}
    let q=queue.unwrap();
    f(s.sim.as_ref().unwrap(),q.unread(reader)?);
    if ffi::gs_reader_request(true,true,true,true).unwrap()==3 {q.read(reader);}
''')
replace('deliver.rs','if plan.valid==0 {return None;}','if plan.valid==0 {return None;} if plan.valid==2 {let _=self.readers[reader.index];}')
section('tape.rs','    fn taped(&mut self, n:', '\n}\n\n/// Identifies a held move',Path('oracle/adapter/tape.rs').read_text())
replace('tape.rs','let key = (event.player, p.view, slot);','let key=contact_token(&event);')
replace('tape.rs','e.at == event.at && contact(e) == key','crate::ffi::gs_contact_match(e.at.0,contact_token(e),event.at.0,key).unwrap()')
replace('tape.rs','let key = contact(&first);','let key=contact_token(&first);')
replace('tape.rs','at + usize::from(moves.get(at).is_some_and(|e| contact(e) == key))','crate::ffi::gs_release_after(at.try_into().unwrap(),moves.get(at).is_some_and(|e|contact_token(e)==key)).unwrap() as usize')
replace('tape.rs','while !self.sim_mut().held_moves().is_empty() {','while crate::ffi::gs_tape_delivery(self.taped.is_some(),!self.sim_mut().held_moves().is_empty()).unwrap()!=0 {')
replace('tape.rs','if let Some((_, admit, _)) = self.taped {','if crate::ffi::gs_tape_delivery(self.taped.is_some(),true).unwrap()==2 { let (_,admit,_)=self.taped.unwrap();')
with (src/'tape.rs').open('a') as file:
    file.write('''
fn contact_token(e:&InputEvent)->u64{
    let (player,view,slot)=contact(e);
    view as u64 | ((player.0 as u64)<<32) | (slot.map_or(0,|i|i as u64+1)<<40)
}
''')
section('live.rs','        match self.restored {', '    #[cfg(debug_assertions)]\n    fn release_at_tick', '''
        match crate::ffi::gs_live_resume(2,self.restored.is_some(),false,self.seeded(Seed::RestoreCallsNobody)).unwrap(){
            5=>self.restored.unwrap()(self,turn),
            _=>Ok(())
        }
    }
    fn resume_if(&mut self,late:bool)->Result<(),Refusal>{
        match crate::ffi::gs_live_resume(1,self.resume.is_some(),late,false).unwrap(){
            1=>{let (resume,held)=self.resume.take().unwrap();resume(self,held)}
            _=>Ok(())
        }
    }
    fn run_resume(&mut self)->Result<(),Refusal>{self.resume_if(false)}
    pub(crate) fn run_resume_before_input(&mut self)->Result<(),Refusal>{
        self.resume_if(self.seeded(Seed::LiveResumeAtTick))
    }
''')
replace('live.rs','if self.seeded(Seed::LiveResumeDoesNothing) {','if crate::ffi::gs_live_release(1,false,self.seeded(Seed::LiveResumeDoesNothing)).unwrap()==0 {')
section('live.rs','            let kind = match event.kind {','            self.queue(InputEvent', '''
            let tag=match &event.kind{K::Pressed(_)=>1,K::Released(_)=>2,K::Axis(..)=>3,_=>4};
            let cancel=event.kind.cancelled_pointer();
            let kind=match (crate::ffi::gs_live_release(tag,cancel.is_some(),false).unwrap(),event.kind){
                (0,_)=>continue,
                (1,K::Pressed(name)|K::Released(name))=>K::Released(name),
                (2,K::Axis(name,_))=>K::Axis(name,[0.;2]),
                (3,_)=>cancel.unwrap(),
                _=>unreachable!()
            };
''')
section('live.rs','            if let Some(rules) = s.restored','            Ok(())\n        })', '''
            match crate::ffi::gs_live_resume(0,s.restored.is_some(),s.seeded(Seed::LiveResumeAtTick),false).unwrap(){
                2=>return s.restored.unwrap()(s,devices::DeviceTurn::Replace),
                3=>s.resume=Some((Self::release_saved,s.sim.as_ref().unwrap().holding())),
                #[cfg(debug_assertions)]
                4=>s.resume=Some((Self::release_at_tick,vec![])),
                _=>unreachable!()
            }
''')
for marker in ['            let draw = s.wanting();','            Ok(Turn {']:
    section('live.rs',marker,'\n        })', '''
            let draw=s.wanting();
            let t=crate::ffi::gs_turn(&s.clock.state,ticks,phase.to_bits(),draw).unwrap();
            Ok(Turn{ticks:t.ticks,phase:f32::from_bits(t.phase),draw:t.draw!=0})''')
replace('live.rs','let moving = owed || self.nudged || self.wants();','let check=!crate::ffi::gs_moving(owed,self.nudged,false).unwrap(); let moving=crate::ffi::gs_moving(owed,self.nudged,check && self.wants()).unwrap();')
section('live.rs','            if !(0.0..=1.0).contains(&phase)', '            #[cfg(debug_assertions)]\n            s.visit_view();','''
            let phase=match crate::ffi::gs_draw_request(false,phase,s.arriving,s.seeded(Seed::ShowsArriving),s.seeded(Seed::WallPhase)).unwrap(){
                4=>return Err(refusal::invalid_frame_phase()),
                6=>return Err(refusal::arriving()),
                3=>wall_phase(),
                1=>phase,
                _=>unreachable!()
            };
''')
section('live.rs','            if let Some(slots) = s\n', '            let bytes = drawn.bytes;', '''
            let slots=s.view_slots.indexed_mut().and_then(|index|index.0.as_mut());
            let plan=crate::ffi::gs_drawn(s.pending.len().try_into().unwrap(),drawn.commands.len().try_into().unwrap(),slots.is_some()).unwrap();
            if plan.dirty!=0 {slots.unwrap().dirty(at);}
            let mut commands=std::mem::take(&mut s.pending);
            let made=plan.prefix as usize;
            commands.extend(drawn.commands);
            assert_eq!(commands.len() as u64,plan.total);
''')
replace('live.rs','if !(0.0..=1.0).contains(&phase) {','if crate::ffi::gs_draw_request(true,phase,false,false,false).unwrap()==5 {')
replace('live.rs','now.map_or(0, |t| t.subsec_nanos()) as f32 / 1e9','crate::ffi::gs_wall_phase(now.map_or(0, |t| t.subsec_nanos())).unwrap()')
# K writes the content trailer. Core lends each content row; Rust gathers
# the rows into slices and allocates the size K states.
section('lib.rs','        let mut with = data::Writer::new();','\n    }\n','''        let source = self.sim().and_then(Sim::content).unwrap_or_default();
        let (mut digests, mut ends, mut payload) = (Vec::new(), Vec::new(), Vec::new());
        source.each(|digest, bytes| {
            digests.push(digest);
            payload.extend_from_slice(bytes);
            ends.push(u32::try_from(payload.len()).expect("a length fits in 32 bits"));
        });
        let width = |n: usize| u32::try_from(n).expect("a length fits in 32 bits");
        let need = ffi::gs_with_content_size(width(save.len()), width(digests.len()), width(payload.len())).unwrap();
        assert!(need != 0, "a length fits in 32 bits");
        let mut with = vec![0; need as usize];
        assert!(ffi::gs_with_content(save, &digests, &ends, &payload, &mut with).unwrap());
        with''')
