from routes import replace


def plan(s):
    s += '''
fn mode(step:&Migration) -> u32 {
    if step.is_typed() {2} else {u32::from(step.destination().is_some())}
}
fn descriptors(steps:&[Migration]) -> Vec<u64> {
    steps.iter().flat_map(|s|[s.source(),s.destination().unwrap_or_default(),u64::from(mode(s))]).collect()
}
fn selected(id:u64, steps:&[Migration], content:bool) -> (crate::ks::GcSavesPlan,Vec<u32>) {
    let words=descriptors(steps);
    let mut chosen=vec![0;steps.len()];
    let p=crate::ks::gc_saves_plan(id,&words,content,&mut chosen).unwrap();
    assert_eq!(p.code,0);
    chosen.truncate(p.count as usize);
    (p,chosen)
}
'''
    s=replace(s,'        for step in steps {\n            if step.source() != p.id', '            let mut wire = Wire::default();','''
        let (_, chosen)=selected(id,steps,false);
        for index in chosen {
            let step=&steps[index as usize];
''')
    s=replace(s,'            let (mut r, mut w) = (Reader::evolving(&bytes, wire)', '        }\n        if REPORT {','''
            let mut raw=vec![0;bytes.len()];
            value=match crate::ks::gc_saves_rewrite(mode(step),&bytes,&mut raw).unwrap() {
                1=>{
                    let (mut r,mut w)=(Reader::evolving(&bytes,wire),Writer::new());
                    let kept=step.rewrite(&mut r,&mut w)?;
                    r.finish()?;
                    kept.then(||w.into_bytes())
                }
                4=>None,
                5=>Some(raw),
                _=>unreachable!(),
            };
''')
    s=replace(s,'                let mut id = Some(entry.id);','                    to.push((id, None, entry.digest','''
                let (p,_)=selected(entry.id,steps,true);
                if !p.removed {
                    let id=p.id;
''')
    s=replace(s,'            if !REPORT && fault != 1 && plan.steps','            let target = if column','''
            let typed=plan.steps.iter().any(|(s,_)|s.is_typed());
            let action=crate::ks::gc_saves_prepare(REPORT,selected,typed,plan.removed,false,fault as u32).unwrap();
            if action==0 {
                to.push((plan.id,Some(plan.now),None,bytes.to_vec()));
                continue;
            }
            if action==1 { continue; }
''')
    s=s.replace('if !plan.removed && (REPORT || fault != 0) {','if action==3 {')
    s=replace(s,'                if !selected\n                    && fault != 1','                    to.push((entry.id, Some(shape.clone())','''
                let equal=!selected && shape.evolved(&target,entry.id,&mut wire).is_ok() && wire.is_empty();
                if crate::ks::gc_saves_prepare(REPORT,selected,typed,plan.removed,equal,fault as u32).unwrap()==0 {
''')
    s=replace(s,'        let changed = !removed','        let at = report.record','''
        let compatible=old.evolved(now,id,&mut Wire::default()).is_ok();
        let changed=crate::ks::gc_saves_change(before,after.unwrap_or_default(),compatible,removed).unwrap();
''')
    s=s.replace('    pending.migrate_content(steps);','''
    pending.migrate_content(steps);
    let registered=super::saved_ids(schema.resources.len(),schema.resources.iter().map(|r|r.id));''')
    s=replace(s,'                schema\n                    .resources\n                    .iter()\n                    .find(|r| r.id == plan.id)', '                    .map(|r| (r.shape)())','''
                let slot=crate::ks::gc_saves_slot(&registered,plan.id).unwrap();
                schema.resources.get(slot as usize)
''')
    s=replace(s, '    let mut columns = Vec::new();','        for (entry, bytes) in entries.iter().zip(values)', """
    let mut to=Parts::default();
    let mut columns=0;
    for (entries,values,column) in [
        (&p.columns,&p.column_rows,true),(&p.resources,&p.resource_values,false)
    ] {
        if !column { columns=super::save_count(to.rows.len()); }
""")
    s=s.replace('to.push((id, None, entry.digest, bytes.to_vec()));','to.push(id,None,entry.digest,bytes);')
    s=s.replace('to.push((plan.id,Some(plan.now),None,bytes.to_vec()));','to.push(plan.id,Some(&plan.now),None,bytes);')
    s=s.replace('to.push((entry.id, Some(shape.clone()), None, bytes.to_vec()));','to.push(entry.id,Some(shape),None,bytes);')
    s=s.replace('to.push((plan.id, Some(plan.now), None, value));','to.push(plan.id,Some(&plan.now),None,&value);')
    s=replace(s,'    for entries in [&mut columns, &mut resources] {','    let mut w = Writer::new();\n    w.raw(MAGIC);','')
    s+="""
#[derive(Default)]
struct Parts {
    rows:Vec<crate::ks::GcSavesPart>,
    types:Writer,
    bodies:Vec<u8>,
}
impl Parts {
    fn push(&mut self,id:u64,shape:Option<&Shape>,digest:Option<u64>,bytes:&[u8]) {
        let start=self.types.as_bytes().len();
        if let Some(s)=shape { s.encode(&mut self.types); }
        self.rows.push(crate::ks::GcSavesPart {
            id,digest:digest.unwrap_or_default(),sealed:u32::from(shape.is_none()),
            shape:super::save_count(start),size:super::save_count(self.types.as_bytes().len()-start),
            value:super::save_count(self.bodies.len()),length:super::save_count(bytes.len()),
        });
        self.bodies.extend_from_slice(bytes);
    }
}
"""
    return s


def admission(s):
    s=replace(s, '        for entry in &p.resources {\n            let slot = (0..schema.resources.len())','        let mut wire = Wire::default();','''
        let saved=saved_ids(2*p.resources.len(),p.resources.iter().flat_map(|r|[r.id,u64::from(r.digest.is_some())]));
        let regs=saved_ids(2*schema.resources.len(),schema.resources.iter().enumerate()
            .flat_map(|(i,r)|[r.id,u64::from(schema.content.contains(&i))]));
        let mut slots=Scratch::<u32,64>::new(p.resources.len());
        let gate=crate::ks::gc_saves_classes(&saved,&regs,&mut slots).unwrap();
        if gate.code!=0 {
            let entry=&p.resources[gate.index as usize];
            return Err(match gate.code {
                1=>LoadError::UnknownResource{id:entry.id},
                2=>LoadError::ResourceClass{id:entry.id,name:schema.resources[gate.slot as usize].name,saved_content:entry.digest.is_some()},
                _=>unreachable!(),
            });
        }
''')
    s=s.replace("fn load_world(", "fn load_world(resource_slots:&[u32],").replace(
        "Self::load_world(&p,", "Self::load_world(&slots,&p,")
    s=replace(s,'            let continued_computed = continued', '                return Err(LoadError::ContentMismatch', """
            let rows: Vec<_> = schema.registration.initialisers.iter().map(|r|
                crate::ks::GcSavesInitialiser{id:r.id,supplied:u32::from(r.supplied)}
            ).collect();
            if !crate::ks::gc_saves_content_digest(saved,current,entry.id,skip,continued,&rows).unwrap() {
""")
    return s


def evolution(s):
    from pathlib import Path
    s+=Path(__file__).with_name('convert.rs').read_text()
    for owner in ('p.now','self.now','old','shape'):
        s=s.replace(owner+'.evolved(', 'super::saved_wire(&'+owner+',')
    s=s.replace('&& shape\n                        .evolved(', '&& super::saved_wire(shape,')
    for spaces in (16,24):
        prefix='\n'+' '*spaces
        s=s.replace('f'+prefix+'.shape'+prefix+'.evolved(', 'super::saved_wire(&f.shape,')
    assert '.evolved(' not in s
    return replace(s,'                let mut w = Writer::new();\n                shape.convert(', '            }\n            self.changes(', '''
                value=if let Some(converted)=convert_flat(shape,&self.now,bytes) {
                    Some(converted)
                } else {
                    let mut w=Writer::new();
                    shape.convert(&self.now,&mut Reader::new(bytes),&[],
                        &mut crate::data::Bytes::Write(&mut w),&mut Vec::new())?;
                    Some(w.into_bytes())
                };
''')
