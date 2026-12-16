from pathlib import Path
"""Keep opaque simulation borrows and producer methods on the host."""
def splice(s,a,b,body):
    i=s.index(a)
    return s[:i]+body+s[s.index(b,i):]

def renderer(s):
    s=s.replace("    moved: Vec<(Scope, Owner)>,","").replace("            moved: Vec::new(),","")
    s=splice(s,'        if format != current','        self.target_format_fixed = true;', '''        match k::rc_target_change(format==current,matches!(format,Format::Rgba8Unorm|Format::Bgra8Unorm),
            self.target_format_fixed,self.gpu.made_any()).unwrap(){
            0=>(),
            1=>return Err(format!("unsupported game target format {format:?}; fix: use Rgba8Unorm or Bgra8Unorm")),
            2=>return Err(format!("game target format is {current:?}, requested {format:?}; fix: use the established format or open a new session")),
            3=>self.gpu.target_format=format,_=>unreachable!()
        }
''')
    s=splice(s,'        if samples == self.gpu.samples()', '        self.gpu.set_samples(samples);','''        match k::rc_sample_change(samples==self.gpu.samples(),self.gpu.made_any()).unwrap(){
            0=>return,1=>panic!("set MSAA sample count before drawing the first frame"),2=>(),_=>unreachable!()
        }
''')
    s=splice(s,'        if name.is_empty()', '        if let Some(hooks) = registered.layers', '''        match k::rc_admit_producer(!name.is_empty(),!registered.pipelines.is_empty(),registered.payload as u64).unwrap(){
            0=>(),1=>crate::refusal::producer_unnamed(),2=>crate::refusal::producer_no_pipeline(name),
            3=>crate::refusal::producer_payload_align(name,registered.payload),_=>unreachable!()
        }
''')
    return splice(s,'        match self.fault(RenderFault::AllViewsOne)', '\n    }','''        ViewId(k::rc_view_key(view.id().0,self.fault(RenderFault::AllViewsOne)).unwrap())''')

def read(s):
    s=s.replace('slot.moved.clear();','self.state.drain(self.state.span(slot.registered.owner,None,true));')
    s=s.replace('!slot.moved.is_empty()','!self.state.span(producer as u32,None,true).is_empty()')
    s=splice(s,'                let start = slot.moved.partition_point','                if cfg!(debug_assertions)',"""
                let pending=self.state.span(producer as u32,scope,false);
                for index in pending.clone() {
                    let owner=self.state.moved_owner(index);
                    let now=pose(&owner);
                    moved.push((owner,now));
                }
                self.state.drain(pending);
""")
    s=splice(s,'        if cfg!(panic = "unwind")', '        self.renderer.seats.set', '''        match k::rc_seat_finish(cfg!(panic="unwind"),self.read,self.had_seat,!seat.known.is_empty(),
            !seat.schedule.is_empty(),seat.serial.is_some()).unwrap(){
            0=>return,1=>(),2=>{seat.presentation=self.presentation.take();seat.serial=None;},_=>unreachable!()
        }
''')
    s=s.replace('if same && looks.serial() > self.serial + 1 && !restored {','''let action=k::rc_sync_read(same,looks.serial(),self.serial,restored,false).unwrap();
        if action==2 {''')
    s=s.replace('if !same || looks.serial() != self.serial || replay {','if k::rc_sync_read(same,looks.serial(),self.serial,restored,replay).unwrap()==1 {')
    s=splice(s,'                if index as usize >= start + per','\n            }\n            if cfg!(debug_assertions)', '''                match k::rc_break_row(index,start as u64,per as u32,words).unwrap(){
                    0=>break,1=>(),2=>{*pending=rest;continue;},_=>unreachable!()
                }''')
    s=splice(s,'            if rows.is_empty()','            slot.store.tie_by_slot','''            if !k::rc_sync_slot(!rows.is_empty(),!moved.is_empty(),scope.is_some(),slot.registered.post.is_some()).unwrap(){
                continue;
            }
''')
    return s.replace('''let over = self.starts_over(sim) && !self.fault(RenderFault::AdvanceUnread);
        if over {
            if self.lifetime.is_some() && sim.looks().serial() == sim.looks().reset_serial() {''','''let step=k::rc_advance_reset(self.starts_over(sim),self.fault(RenderFault::AdvanceUnread),
            self.lifetime.is_some(),sim.looks().serial()==sim.looks().reset_serial()).unwrap();
        if step!=0{
            if step==2{''')

def pose_map(s):
    folder=Path(__file__).resolve().parent
    transport=(folder.parents[1]/'storage/oracle/adapter/endpoints.rs').read_text().split('pub(crate) fn encode(')[0]
    return (folder/'adapter/pose.rs').read_text()+transport


def world(s):
    s=splice(s,'        let notify = self.state.sub_count','        let (state, slots, counters)',"""        let notify=self.state.subscribed() && at<self.state.extent();
""")
    s=s.replace('state.logical[0][at + k] == *pose','state.get(slot) == *pose')
    s=s.replace('state.logical[0][at + k] = *pose;', 'state.set(slot,*pose);')
    s=s.replace('self.state.sub_count > 0','self.state.subscribed()')
    s=s.replace('self.state.logical[0].len()', 'self.state.extent()')
    s=s.replace('self.state.logical[0][i]', 'self.state.get(i as u32)')
    s=s.replace('self.state.logical[0].fill(Pose::IDENTITY);','self.state.clear_entities();')
    s=s.replace('s.moved.binary_search_by_key(&Some(id), |m| m.0).is_ok()',
                '!self.state.span(s.registered.owner,Some(id),false).is_empty()')
    s=s.replace('slot.moved.is_empty()', 'self.state.span(slot.registered.owner,None,true).is_empty()')
    s=splice(s,'                let dense = !slot_by_slot','                let mut visit', '''                let dense=k::rc_dense_page(&words,whole,slot_by_slot).unwrap();
''')
    s=splice(s,'                            let mut run = 0..0;', '\n                        }\n                    }\n                }','''                            let mut runs=[0;256];
                            let n=k::rc_page_runs(&words[..per/64],&mut runs).unwrap() as usize;
                            for &span in &runs[..n]{
                                copy((span&65535)as usize..(span>>16)as usize);
                            }''')
    s=splice(s,'                    let mut bits = if dense','\n                }\n                if dense', """                    let mut rows=[0;64];
                    let count=k::rc_sync_marks(word,presence,dense,&mut rows).unwrap();
                    for &row in &rows[..count as usize] {
                        let offset=w*64+(row&63) as usize;
                        let values=if row&64==0 { &[][..] } else {
                            std::slice::from_ref(page.as_ref().unwrap().get(offset).unwrap())
                        };
                        visit((number*per+offset) as u32,values);
                    }""")
    s=splice(s,'                            while break_at < breaks.len()', '                            let run = &values', """                            let step=k::rc_sync_run(&breaks,break_at,index,end,over).unwrap();
                            break_at=step.cursor;
                            let (next,broken)=(step.end,step.broken!=0);
""")
    s=splice(s,'        if seat.serial != Some(looks.serial())','            self.read_looks(', '''        let read=k::rc_read_overlay(seat.serial==Some(looks.serial()),whole,moved,reset).unwrap();
        if read!=0{
            let since=seat.serial.filter(|_|read==1);
''')
    return s.replace('if (self.counters != before && (changed || moved))\n            || was','if k::rc_seat_changed(self.counters!=before,changed,moved,was').replace(
        '                )\n        {\n            seat.epoch += 1;', '                )).unwrap()\n        {\n            seat.epoch += 1;')

def install(src):
    for name,adapt in [('renderer',renderer),('renderer/world',world),('renderer/pose_map',pose_map),('renderer/sync',read)]:
        p=src/(name+'.rs')
        p.write_text(adapt(p.read_text()).replace('k::rc_','crate::rc_native::rc_').replace('use crate::rc_native as k;',''))
