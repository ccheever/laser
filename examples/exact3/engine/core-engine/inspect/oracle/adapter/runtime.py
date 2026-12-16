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
    src=src.replace('details: BTreeMap<u64, Detail>,','details: Vec<Detail>,\n    turn_ids: Vec<u64>,')
    src=src.replace('details: BTreeMap::new(),','details: Vec::new(),turn_ids:Vec::new(),')
    src=src.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeSet;')
    src=src.replace('dev.details.retain(|&index, _| index >= before);','''
            let n=k::ce_inspect_forget(&mut dev.turn_ids,before).unwrap() as usize;
            dev.turn_ids.truncate(dev.turn_ids.len()-n);
            dev.details.drain(..n);''')
    src=section(src,'            dev.details.insert(', '        }\n    }\n\n    pub(super) fn attach_write_sources','''
            let detail=Detail{target,handler,old:vec![None;write_count],refusal};
            dev.turn_ids.push(0);
            let word=k::ce_inspect_record(&mut dev.turn_ids,index).unwrap();
            assert!(word>=0);
            let at=word as u32 as usize;
            if word>>32!=0 {
                dev.turn_ids.pop();
                dev.details[at]=detail;
            }else{
                dev.details.insert(at,detail);
            }
''')
    src=replace(src,'detail','''
        let dev=self.inspect.dev.as_ref()?;
        let at=usize::try_from(k::ce_detail(&dev.turn_ids,turn).unwrap()).ok()?;
        dev.details.get(at)''')
    src=src.replace('let Some(detail) = dev.details.get_mut(&index) else {','let Ok(at)=usize::try_from(k::ce_detail(&dev.turn_ids,index).unwrap()) else {return};\n        let Some(detail)=dev.details.get_mut(at) else {')
    src=section(src,'        let mask = cfg!(exact_native) && secure;', '    }\n\n    /// Borrow the open', '''
        let mask=k::ce_inspect_mask(cfg!(exact_native),secure,detail.refusal.is_some()).unwrap();
        let mut names=Vec::new();
        let ends:Vec<_>=old_slots.iter().map(|(name,_)|{
            names.extend_from_slice(name.as_bytes());
            u32::try_from(names.len()).unwrap()
        }).collect();
        detail.old=writes.iter().map(|name|{
            match k::ce_inspect_old(&names,&ends,name.as_bytes(),mask&1!=0).unwrap(){
                -2=>Some("\\"•••\\"".into()),
                -1=>None,
                n=>Some(old_slots[usize::try_from(n).unwrap()].1.clone()),
            }
        }).collect();
        if mask&2!=0 {detail.refusal=Some("secure input was refused".into())}
''')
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
    src=src.replace('|site| sites.contains(&site)','|site| k::ce_mounted(sites,site).unwrap()')
    src=src.replace('if !self.plan().component_uses.is_empty() {\n            return None;', 'if !k::ce_plain_mounts(self.plan().component_uses.len().try_into().unwrap()).unwrap() {\n            return None;')
    a=src.index('    fn mounts<const')
    b=src.index('        let Some(dev)',a)
    src=src[:b]+part('mounts')+src[src.index('    }\n\n    /// For each plan node',b):]
    src=section(src,'                if live.contains(&(region, index, scope.use_id))','                let caller = node.use_id', '''
                let live=live.contains(&(region,index,scope.use_id));
                let (kind,now)=match k::ce_excluded(r.kind as u8,index as u64,live).unwrap() {
                    0=>{frame_reads.push(Vec::new());continue}
                    1=>{frame_reads.push(reads);continue}
                    2=>("condition","false"),3=>("condition","true"),
                    4=>("list","empty"),5=>("match","none"),6=>("match","some"),
                    _=>unreachable!()
                };
''')
    src=replace(src,'subject_reads',part('reads'),'')
    src=replace(src,'pending_more','''
        let Some(values)=self.session.as_ref().and_then(|s|s.resource_tail(name)) else {return false};
        let tail=values.map(|v|match v {exact_plan::Value::Bool(true)=>2,exact_plan::Value::Bool(false)=>1,_=>0});
        k::ce_pending_more(&tail).unwrap()''')
    src=src.replace('if slots.len() < visible.len() {','if k::ce_failure_read(true,false,visible.len().try_into().unwrap(),slots.len().try_into().unwrap()).unwrap()==1 {')
    return src
