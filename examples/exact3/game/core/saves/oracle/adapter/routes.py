from pathlib import Path


def replace(s, left, right, body):
    i = s.index(left)
    return s[:i]+body+s[s.index(right, i):]


def routes(s):
    s += '''
fn path_ids(m: &Migrations) -> Vec<u64> {
    m.paths.iter().flat_map(|(id,_)|[id.logic,id.content]).collect()
}
fn chain_ids(r: crate::ks::GcSavesRoute) -> (Identity,Identity) {
    (Identity{logic:r.from_logic,content:r.from_content},
     Identity{logic:r.to_logic,content:r.to_content})
}
'''
    s=replace(s,'        if !(current == migrations.current','        migrations.paths.push((old, steps))','''
        let status = crate::ks::gc_saves_direct(&path_ids(&migrations),old.logic,old.content,
            current.logic,current.content,migrations.current.logic,migrations.current.content).unwrap();
        if status != 0 { migrations.invalid.get_or_insert((old,current)); }
''')
    s=replace(s,'        if current != migrations.current','                // Verify consecutive typed','''
        let words:Vec<u64>=edges.iter().flat_map(|(a,b,_)|[a.logic,a.content,b.logic,b.content]).collect();
        let validation=crate::ks::gc_saves_routes(&path_ids(&migrations),&words,current.logic,current.content,
            migrations.current.logic,migrations.current.content).unwrap();
        if validation.code!=0 { err.get_or_insert(chain_ids(validation)); }
        if err.is_none() {
            let mut indices=vec![0;edges.len()];
            for (i,(start_from,_,_)) in edges.iter().enumerate() {
                let route=crate::ks::gc_saves_flatten(&words,i as u32,current.logic,current.content,&mut indices).unwrap();
                if route.code!=0 {
                    err.get_or_insert(chain_ids(route));
                    break;
                }
                let flattened:Vec<Migration>=indices[..route.count as usize].iter()
                    .flat_map(|&j| edges[j as usize].2.iter().cloned()).collect();
''')
    s=replace(s,'        saved == current','    }\n    /// The earlier identities','''
        let def=self.load_hook.as_ref().map(|m|m.definition());
        let build=def.map_or(current,|m|m.current);
        let invalid=def.is_some_and(|m|m.invalid.is_some() || m.invalid_chain.is_some());
        crate::ks::gc_saves_accepts(&def.map(path_ids).unwrap_or_default(), invalid, saved.logic,saved.content,
            current.logic,current.content,build.logic,build.content).unwrap()
''')
    s=replace(s,'        self.load_hook\n            .as_ref()\n            .map(|m| m.definition())\n            .filter','    }\n    /// Breaks migration','''
        let m=self.load_hook.as_ref()?.definition();
        let index=crate::ks::gc_saves_target(&path_ids(m),saved.logic,saved.content,
            m.invalid.is_some() || m.invalid_chain.is_some()).unwrap();
        (index!=0).then_some(m.current)
''')
    s=s.replace('let steps = definition.and_then(|m| m.paths.iter().find(|p| p.0 == identity));','''
    let steps=definition.and_then(|m| {
        let index=crate::ks::gc_saves_target(&path_ids(m),identity.logic,identity.content,false).unwrap();
        index.checked_sub(1).map(|i|&m.paths[i as usize])
    });''')
    return s


def adopt(s):
    s=replace(s,'fn report_has_changes','impl Sim {','''
fn wire(d: &crate::Description) -> Vec<u8> {
    let mut w=Writer::new();
    w.u32(d.tick_rate);
    w.u64(d.chance);
    d.content.encode(&mut w);
    d.arguments.encode(&mut w);
    for group in [&d.columns,&d.resources] {
        w.len(group.len());
        for (id,shape) in group { w.u64(*id); shape.encode(&mut w); }
    }
    w.into_bytes()
}
''')
    return s[:s.index('        let header = Sim::inspect')]+'''
        use crate::ks as k;
        let header=Sim::inspect(bytes).map_err(|e| {
            let r=k::gc_saves_adopt(false,false,0,0,current_identity.logic,current_identity.content).unwrap();
            AdoptRefusal {reason:e.to_string(),saved_identity:None,identity_changed:r.changed}
        })?;
        let old=header.identity;
        let now=current_identity;
        let accepted=G::registration().accepts_identity(old,now);
        let r=k::gc_saves_adopt(true,accepted,old.logic,old.content,now.logic,now.content).unwrap();
        let saved_identity=r.known.then_some(old);
        if r.action==1 {
            let mut text=[0;256];
            let n=k::gc_saves_refusal(old.logic,old.content,now.logic,now.content,&mut text).unwrap();
            return Err(AdoptRefusal {reason:String::from_utf8(text[..n as usize].to_vec()).unwrap(),
                saved_identity,identity_changed:r.changed});
        }
        let (sim,report)=Sim::load_reported_with::<G>(bytes,content).map_err(|e|
            AdoptRefusal {reason:e.to_string(),saved_identity,identity_changed:r.changed})?;
        let mut counters:Vec<_>=report.records.iter().flat_map(|x| [x.migrated,x.changed,x.defaulted,x.removed]).collect();
        counters.extend(report.fields.iter().flat_map(|x|[x.changed,x.defaulted,x.removed]));
        let current=if r.changed { Vec::new() } else {wire(&Sim::describe::<G>())};
        let result=k::gc_saves_outcome(r.changed,&wire(&header.description),&current,&counters).unwrap();
        Ok((sim,match result {0=>AdoptOutcome::Continued,1=>AdoptOutcome::Restored(report),_=>unreachable!()}))
    }
}
'''
