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
    let mut events=crate::gestures::plan(kind,Player(0),view,point,point,0,0,false,view_size_px,scale,Tick(0),0)?;
    let InputKind::Pointer(ptr)=events.pop().unwrap().kind else {unreachable!()};
    Ok(ptr)
}
''')
    f=src/'json/parse.rs'
    code=f.read_text()
    f.write_text(code[:code.index("pub(super) struct Parser")]+(here/'parse.rs').read_text()
                 +code[code.index("pub(super) fn parse_point"):])
    f=src/'json/encode.rs'
    f.write_text(f.read_text().split('pub(super) fn quote(')[0]+'''
pub(super) fn quote(s:&str)->String{
    let mut dst=vec![0;6*s.len()+2];
    let n=pt::pt_quote(s.as_bytes(),&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
pub(super) fn hex_encode(s:&[u8])->String{
    let mut dst=vec![0;2*s.len()];
    assert_eq!(pt::base_hex(s,&mut dst).unwrap() as usize,dst.len());
    String::from_utf8(dst).unwrap()
}
''')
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
