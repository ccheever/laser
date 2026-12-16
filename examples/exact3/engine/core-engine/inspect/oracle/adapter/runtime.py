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
        let handle=k::ce_inspect_turn(&self.shell,self.log.forgotten,self.log.turns.len().try_into().unwrap(),index).unwrap();
        let writes:Vec<&str>=handle.checked_sub(1).into_iter()
            .flat_map(|i|self.log.turns[i as usize].writes.iter().map(|w|w.slot.as_str())).collect();
        dev.details.patch(index,target,handler,&writes,&old_slots,secure);
''')
    src+='\n'+part('ledger')
    src=section(src,'        let tokens = self\n            .style_snapshot()', '        let dev = self.inspect.dev.as_mut()?;', '''
        let snapshot=self.style_snapshot().ok();
        let tokens=inspect_site_tokens(&self.shell,snapshot.as_ref(),node);
''')
    src+='\n'+part('tokens')
    src=section(src,'        if self.session.is_none() {\n            return Err("open a URL', '        read(self.plan(), app)', '''
        let app=match k::ce_inspect_directory_loan(&self.shell,self.inspect.dev.is_some()).unwrap(){
            0=>return Err("open a URL before reading development facts".into()),
            1=>Path::new("."),
            2=>self.inspect.dev.as_ref().unwrap().directory.as_path(),
            _=>unreachable!(),
        };
''')
    src=section(src,'        let Some(session) = &self.session else {', '        let mut numbers = self.view.numbers.clone();', '''
        let mut work=[0u64;1];
        if k::ce_inspect_projection(&self.shell,0,cfg!(exact_native),0,0,&mut work).unwrap()==0 {return Ok(None)}
        let session=self.session.as_ref().unwrap();
''')
    src=section(src,'        #[cfg(debug_assertions)]\n        if let Some(dev) = self.inspect.dev.as_ref() {\n            dev.visits\n', '        Ok(Some(projection.tables))', '''
        #[cfg(debug_assertions)]
        let visits=self.inspect.dev.as_ref().map_or(0,|d|d.visits.get() as u64);
        #[cfg(not(debug_assertions))]
        let visits=0;
        let action=k::ce_inspect_projection(&self.shell,1,cfg!(exact_native),visits,projection.tables.items.len() as u64,&mut work).unwrap();
        assert!(action>=3);
        #[cfg(debug_assertions)]
        if let Some(dev)=self.inspect.dev.as_ref(){dev.visits.set(work[0] as usize)}
        #[cfg(not(exact_native))]
        if action==3 {self.view.scene.mark_input_stamp()}
''')
    src=section(src,'        let session = self\n            .session\n            .as_ref()\n            .ok_or("open the app before reading its state', '        paths\n', '''
        if self.shell.session==0 {return Err("open the app before reading its state".into())}
        let session=self.session.as_ref().unwrap();
''')
    src=src.replace('let session = self.session.as_ref()?;', 'if self.shell.session==0 {return None}\n        let session=self.session.as_ref().unwrap();')
    src=src.replace('let Some(session) = self.session.as_ref() else {\n            return Ok(false);\n        };','if self.shell.session==0 {return Ok(false)}\n        let session=self.session.as_ref().unwrap();')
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
        if self.shell.session==0 {return false}
        let Some(values)=self.session.as_ref().unwrap().resource_tail(name) else {return false};
        let tail=values.map(|v|match v {exact_plan::Value::Bool(true)=>2,exact_plan::Value::Bool(false)=>1,_=>0});
        k::ce_pending_more(&tail).unwrap()''')
    src=src.replace('if slots.len() < visible.len() {','if k::ce_failure_read(true,false,visible.len().try_into().unwrap(),slots.len().try_into().unwrap()).unwrap()==1 {')
    return src
