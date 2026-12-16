from pathlib import Path as P

def part(name):
    return P('oracle/adapter/'+name+'.rs').read_text()

def section(src,a,b,text):
    start=src.index(a)
    return src[:start]+text+src[src.index(b,start):]

def runtime(src,replace):
    src=src.replace('EventKind, Opcode, Plan, RegionKind, SlotsId','EventKind, Plan, SlotsId')
    src=src.replace('let mut engine = match (portable, test) {','let mut engine = match k::ce_compiled(portable.is_ok(),cfg!(exact_native),test).unwrap() {')
    src=src.replace('(Err(_), true) => {','2 => {').replace('(result, _) => result?,','_ => portable?,')
    src=src.replace('details: BTreeMap<u64, Detail>,','details: History,')
    src=src.replace('details: BTreeMap::new(),','details: History::default(),')
    src=src.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeSet;')
    src=src.replace('dev.details.retain(|&index, _| index >= before);','dev.details.forget(before);')
    src=section(src,'            dev.details.insert(', '        }\n    }\n\n    pub(super) fn attach_write_sources','''
            dev.details.put(index,target,handler,refusal,write_count);
''')
    src=replace(src,'detail','        self.inspect.dev.as_ref()?.details.get(turn)')
    src=section(src,'        let writes: Vec<String> = self', '    }\n\n    /// Borrow the open', '''
        let Some(dev)=&mut self.inspect.dev else {return};
        let indices:Vec<_>=self.log.turns.iter().map(|t|t.index).collect();
        let rank=k::ce_inspect_last(&indices,index).unwrap();
        let writes:Vec<&str>=usize::try_from(rank).ok().into_iter()
            .flat_map(|i|self.log.turns[i].writes.iter().map(|w|w.slot.as_str())).collect();
        dev.details.patch(index,target,handler,&writes,&old_slots,secure);
''')
    src+='\n'+part('ledger')
    src=src.replace('if self.session.is_none() {\n            return Err("open a URL', 'if k::ce_read_development(self.session.is_some(),self.inspect.dev.is_some()).unwrap()==0 {\n            return Err("open a URL')
    src=src.replace('let Some(session) = &self.session else {\n            return Ok(None);\n        };','if k::ce_walk(self.session.is_some(),0,cfg!(exact_native)).unwrap()==0 {return Ok(None)}\n        let session=self.session.as_ref().unwrap();')
    src=src.replace('        self.view.scene.mark_input_stamp();','        if k::ce_walk(true,1,cfg!(exact_native)).unwrap()==3 {self.view.scene.mark_input_stamp()}')
    src=section(src,'        Ok(scene\n            .reading_order()', '    }\n\n    /// The committed value','''
        let rows: Vec<_>=scene.reading_order().into_iter().map(|node|scene.row::<exact_scene::Text>(node)).collect();
        let present:Vec<_>=rows.iter().map(|v|v.is_some() as u8).collect();
        let mut positions=vec![0;rows.len()];
        let n=k::ce_screen(&present,&mut positions).unwrap();
        Ok(positions[..usize::try_from(n).unwrap()].iter().map(|&i|rows[i as usize].as_ref().unwrap().1.clone()).collect())
''')
    src=src.replace('format!("state `{path}` is not declared by the running app; reopen it")','''{
                    let mut msg=vec![0;path.len()+64];
                    let n=k::ce_state(path.as_bytes(),&mut msg).unwrap();
                    msg.truncate(usize::try_from(n).unwrap());
                    String::from_utf8(msg).unwrap()
                }''')
    src=src.replace('dev.visits.replace(0)','{let mut n=[dev.visits.get() as u64];let v=k::ce_take_development_visits(&mut n).unwrap();dev.visits.set(n[0] as usize);v as usize}')
    src=replace(src,'scene','        self.inspect_mounts(0,&[]).into_iter().map(|(m,_)|m).collect()')
    src=replace(src,'selection_scene','        self.inspect_mounts(1,&[])')
    src=replace(src,'mounted','        self.inspect_mounts(2,sites).into_iter().map(|(m,_)|m).collect()')
    src=replace(src,'plain_mounts','''
        if !k::ce_plain_mounts(self.plan().component_uses.len().try_into().unwrap()).unwrap(){return None}
        Some(self.inspect_mounts(3,&[]).into_iter().map(|(m,_)|(m.site,m.keys.unwrap_or_default())).collect())''')
    src=section(src,'    fn mounts<const','    /// For each plan node',part('mounts')+'\n')
    src=section(src,'        let live = self\n            .style_snapshot()', '                let caller = node.use_id',part('reads'))
    src=src.replace('region: u64::from(region.0),','region: u64::from(region),')
    src=section(src,'                break;\n            }\n        }\n        Some(out)', '        Some(out)', '        }\n')
    src=section(src,'fn subject_reads(', '#[cfg(test)]\nmod tests;', '')
    src=src.replace('use std::collections::BTreeSet;', '').replace('EnclosingArm, ResolvedNode, UseViews','UseViews')
    src=replace(src,'pending_more','''
        let Some(values)=self.session.as_ref().and_then(|s|s.resource_tail(name)) else {return false};
        let tail=values.map(|v|match v {exact_plan::Value::Bool(true)=>2,exact_plan::Value::Bool(false)=>1,_=>0});
        k::ce_pending_more(&tail).unwrap()''')
    src=src.replace('if slots.len() < visible.len() {','if k::ce_failure_read(true,false,visible.len().try_into().unwrap(),slots.len().try_into().unwrap()).unwrap()==1 {')
    return src
