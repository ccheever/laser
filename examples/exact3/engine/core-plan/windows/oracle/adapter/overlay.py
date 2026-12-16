"""Replace only production blocks in the disposable crate, preserving test sources."""
import re, shutil
from pathlib import Path
here=Path(__file__).resolve().parent

def edit(file, first, last, replacement):
    text=file.read_text()
    assert text.count(first)==1,first
    begin=text.index(first)
    end=text.index(last,begin+len(first))
    file.write_text(text[:begin]+replacement+text[end:])

def body(file, name, replacement):
    text=file.read_text()
    start=text.index('fn '+name+'(')
    begin=text.index('{',start)+1
    depth=1
    end=begin
    while depth:
        depth+=int(text[end]=='{')-int(text[end]=='}')
        end+=1
    file.write_text(text[:begin]+'\n'+replacement+'\n    '+text[end-1:])

def overlay(src,change):
    path=src/'list'
    ls=src/'list.rs'
    edit(ls,'#[derive(Default)]\nstruct Zeroes {','/// The outer core turn',(here/'zeroes.rs').read_text()+'\n')
    shutil.copyfile(here/'nodes.rs',path/'nodes.rs')
    body(ls,'below','abi::cp_windows_below(parent.as_bytes(),path.as_bytes()).unwrap()')
    node_key(ls)
    body(ls,'charge_row','''
        let mut dst=[0];
        if abi::cp_windows_charge(total as u64,row as u64,limit as u64,&mut dst).unwrap(){
            Ok(dst[0] as usize)
        }else{Err(Trap::ValueTooLarge{pc:0}.at(ReadSite::Region(self.site.region)))}
    ''')
    edit(ls,'        let sp = self.staged_prefix.len();','\n    }','''
        let loan=abi::cp_windows_row(index.try_into().ok()?,self.staged_prefix.len() as u32,
            (self.prefix.len()-self.staged_pop_front) as u32,self.items.len() as u32,
            (self.suffix.len()-self.staged_pop_back) as u32,self.staged_suffix.len() as u32).unwrap();
        let i=loan as u32 as usize;
        match loan>>32 {
            0=>None,1=>self.staged_prefix.get(i),2=>self.prefix.get(i),3=>self.items.get(i),
            4=>self.suffix.get(i),5=>self.staged_suffix.get(i),_=>unreachable!()
        }''')
    change(ls,'(stamp == generation).then_some(id)','abi::cp_session_shown_target(stamp,generation).unwrap().then_some(id)')
    edit(ls,'        let body_changed = enclosing_changed','        let work = if subject_changed','''
        let plan=abi::cp_list_prepare(change as u32,!self.subject.is_disjoint(changed),self.body_reads_any(changed),
            !writes.is_empty() && next.enclosing_reads(self.body_cells(),writes),
            !writes.is_empty() && next.enclosing_reads(self.subject.iter().copied(),writes)).unwrap();
        let subject_changed=plan&2!=0;
        let body_changed=plan&4!=0;
        let index_turn=(plan&1!=0).then(|| IndexTurn::arm(self));
''')
    edit(ls,'            if body_changed {\n                if enclosing_changed','            (0, 0)','''
            if plan&4!=0 {
                next.invalidate(&mut self.index.borrow_mut()).map_err(corrupt)?;
            } else if plan&8!=0 {
                next.invalidate_for_changes(self,&mut self.index.borrow_mut(),changed).map_err(corrupt)?;
            }
''')
    for i,marker in enumerate(['if old_start == 0 && new_start == 0 && count == old_len',
        'if old_start == 0\n                    && count == old_len','if old_start == 0\n                    && new_start == 0','if new_start == 0\n                    && count == found.len'],1):
        prefix=''
        if i==1:
            prefix='''let run=abi::cp_windows_run(old_len as u32,found.len as u32,old_start as u32,new_start as u32,
                count as u32,(self.prefix.len()-self.staged_pop_front) as u32,
                (self.suffix.len()-self.staged_pop_back) as u32).unwrap();
                '''
        edit(ls,marker,'{',prefix+f'if run=={i} ')
    forest=path/'forest.rs'
    body(forest,'slot_key','abi::cp_windows_slot_key((u64::from(id.generation)<<32)|u64::from(id.slot)).unwrap()')
    body(forest,'slot','let word=abi::cp_windows_slot_key(key).unwrap(); SlotId{slot:word as u32,generation:(word>>32) as u32}')
    body(forest,'is_empty','abi::cp_forest_empty(self.registry.is_some(),!self.edited.is_empty(),!self.sites.is_empty(),self.budget.is_some(),self.panels.is_some()).unwrap()')
    edit(forest,'            if self.landing.retiring.contains(&id)','            {\n                continue;', '''            if !abi::cp_forest_prepare_turn(self.landing.retiring.contains(&id),self.landing.found.contains_key(path),
                self.landing.placed.contains_key(&id),self.landing.scheduled.contains_key(&id),turn.collection(id).is_some()).unwrap()
''')
    edit(forest,'        let changed = cells\n','            let readers = self.0.entry','''
        for cell in cells {
            let action=abi::cp_forest_subscribe(holds(old,cell),holds(new,cell),windows.readers.get(cell).is_some()).unwrap();
            if action==0 {continue}
            let current=&windows.readers[cell];
''')
    change(forest,'if holds(new, cell) {','if action==1 {')
    change(forest,'impl Budget {','''impl Budget {
    fn send(&mut self,op:u32,bytes:usize)->(u32,[u64;4]){
        let mut msg=[self.outer as u64,self.windows as u64,0,0];
        let status=abi::cp_windows_budget(&mut msg,op,bytes as u64).unwrap();
        self.outer=msg[0] as usize;
        self.windows=msg[1] as usize;
        (status,msg)
    }''')
    body(forest,'remaining','let mut b=self; b.send(0,0).1[2] as usize')
    body(forest,'remaining_for_outer','let mut b=self; b.send(0,0).1[3] as usize')
    edit(forest,'        self.windows = self\n','        Ok(())','        if self.send(2,old).0==2 {return Err(CoreFault::IntegerOverflow)}\n')
    body(forest,'charge','if self.send(1,bytes).0!=0 {return Err(Trap::ValueTooLarge{pc:0}.at(ReadSite::Region(region)))} Ok(())')
    body(forest,'check','let mut b=*self; if b.send(0,0).0!=0 {return Err(Trap::ValueTooLarge{pc:0}.at(ReadSite::Region(region)))} Ok(())')
    body(forest,'charge_outer','if self.landing.budget.send(3,bytes).0!=0 {return Err(Trap::ValueTooLarge{pc:0})} Ok(())')
    body(forest,'release_outer','assert_ne!(self.landing.budget.send(4,bytes).0,2);')
    invalid=path/'invalidation.rs'
    change(invalid,'pub(super) enum EnclosingChange','#[derive(Clone,Copy)] pub(super) enum EnclosingChange')
    body(invalid,'refreshes_rows','abi::cp_windows_refreshes(*self as u32).unwrap()')
    edit(invalid,'        if moved && self.subject_enclosing','        // Formatting','')
    edit(invalid,'        for &id in &self.subject_props','\n    }','''
        let args:Vec<u8>=self.subject_props.iter().map(|&id|match(old.component_prop(id),new.component_prop(id)){
            (Some(a),Some(b)) if same(a,b)=>0,
            (None,None) if self.site.literal_argument(p,id)=>3,
            (None,None)=>2,
            _=>1,
        }).collect();
        [EnclosingChange::Same,EnclosingChange::Context,EnclosingChange::Rows,EnclosingChange::Membership]
            [abi::cp_list_enclosing_change(moved,self.subject_enclosing,self.row_enclosing.get(),props_changed,&args).unwrap() as usize]''')
    edit(invalid,'        let mut mounted_rows =','                let id = &old.row(i).identity;', '''
        let mut rows=Vec::new();
        let mut cells=Vec::new();
        for m in &old.mounted {
            if let Child::Row(i)=m.child {
                rows.extend([i as u32,u32::from(!m.reads.is_disjoint(changed))]);
            }
        }
        for &cell in changed {
            let total=old.measured_reads.cells.get(cell as u64).copied().unwrap_or(0);
            let mounted=old.mounted.iter().filter(|m|matches!(m.child,Child::Row(i) if old.measured_reads.rows.get(i as u64).is_some_and(|r|r.contains(&cell)))).count();
            cells.extend([total as u32,mounted as u32]);
        }
        let mut dirty=vec![0;rows.len()/2];
        let count=abi::cp_list_invalidate(&rows,&cells,&mut dirty).unwrap();
        if count!=0 {
            for &row in &dirty[..count as usize] {
                let i=row as usize;
''')
    render=path/'render.rs'
    body(render,'charge_outer','''
        let mut dst=[0];
        if !abi::cp_windows_allowance(self.left as u64,bytes as u64,false,&mut dst).unwrap(){
            return Err(Trap::ValueTooLarge{pc:0}.at(ReadSite::Region(self.region)))
        }
        self.left=dst[0] as usize;
        Ok(())''')
    body(render,'release_outer','let mut dst=[0];assert!(abi::cp_windows_allowance(self.left as u64,bytes as u64,true,&mut dst).unwrap());self.left=dst[0] as usize;')
    body(render,'entered_fill','self.row_enclosing.set(abi::cp_windows_input(self.row_enclosing.get(),true,false,false).unwrap());')
    edit(render,'        let Some((only, style))','!crate::links::forest','''
        let mut dirty=[0;2];
        let mut n=0;
        for &cell in self.reads.intersection(changed).take(2) {dirty[n]=cell as u32;n+=1;}
        let only=self.style.as_ref().map_or(0,|entry|entry.0 as u32);
        match abi::cp_windows_changed(&dirty[..n],self.style.is_some(),only).unwrap(){
            0=>return false,1=>return true,_=>{}
        }
        let style=&self.style.as_ref().unwrap().1;
        ''')
    edit(render,'            let cell = style.reads.difference','            cell.map','''
            let body:Vec<_>=reads.iter().map(|&n|n as u32).collect();
            let extra:Vec<_>=style.reads.iter().map(|&n|n as u32).collect();
            let mut result=vec![0;body.len()+extra.len()];
            let answer=abi::cp_list_render(&body,&extra,&mut result).unwrap();
            reads=result[..(answer>>32) as usize].iter().map(|&n|n as usize).collect();
            let cell=(answer as u32!=u32::MAX).then_some(answer as u32 as usize);
''')
    feedback=path/'feedback.rs'
    body(feedback,'physical_max','abi::cp_windows_physical(index.total_height(),port.padding[0] as f64,port.padding[2] as f64,port.height as f64).unwrap()')
    body(feedback,'row_width','abi::cp_windows_width(port.width as f64,port.padding[1] as f64,port.padding[3] as f64).unwrap()')
    body(feedback,'appkit_scroll_lead',(here/'scroll.rs').read_text())
    body(feedback,'row_window',(here/'row_window.rs').read_text())
    edit(feedback,'                let target = match block','\n            };','''
                let tag=match block {"center"=>1,"end"=>2,"nearest"=>3,_=>0};
                let target=abi::cp_windows_seek_target(top,index.leading(),height,extent,list.offset,max_offset,tag).unwrap();
                Some((slot,pos,target))''')
    edit(feedback,'        if measured && !within_start','\n    }','''
        let mut dst=[0;2];
        let flags=self.start_armed as u32 | (self.edge_armed as u32)<<1;
        let result=abi::cp_window_feedback(flags,measured,within_start,within_end,handles_start,handles_end,
            self.offset,index.leading(),index.max_offset(height),index.scroll_extent(),before.0,before.1,&mut dst).unwrap();
        self.start_armed=result&1!=0;
        self.edge_armed=result&2!=0;
        Ok(WindowFeedback{offset:f64::from_bits(dst[0]),maximum:f64::from_bits(dst[1]),
            measured:result&16!=0,reached_start:result&4!=0,reached:result&8!=0})''')

def node_key(ls):
    body(ls,'key','''
        let (space,i,identity)=match child {
            Child::Row(i)=>(false,i,self.row(i).identity.as_bytes()),
            Child::Space(i,_)=>(true,i,&[][..]),
        };
        let mut data=vec![0;14.max(4+identity.len())];
        let n=abi::cp_windows_key(space,i.try_into().unwrap(),identity,&mut data).unwrap();
        assert_ne!(n,0);
        data.truncate(n as usize);
        String::from_utf8(data).unwrap()
    ''')
