from pathlib import Path


def replace(s, left, right, body):
    i = s.index(left)
    return s[:i]+body+s[s.index(right, i):]


def routes(s):
    s=s.replace('format!($message)', '''{
        let mut dst=[0;512];
        let n=crate::ks::gc_saves_diagnostic(&[$($arg),*],&mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }''')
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
                let route=crate::ks::gc_saves_flatten(&words,super::save_count(i),current.logic,current.content,&mut indices).unwrap();
                if route.code!=0 {
                    err.get_or_insert(chain_ids(route));
                    break;
                }
                let flattened:Vec<Migration>=indices[..route.count as usize].iter()
                    .flat_map(|&j| edges[j as usize].2.iter().cloned()).collect();
''')
    s=replace(s,'                // Verify consecutive typed','                if err.is_some()', '''
                let mut live=vec![0;2*flattened.len()];
                let mut checks=vec![0;2*flattened.len()];
                let count=crate::ks::gc_saves_hops(&descriptors(&flattened),&mut live,&mut checks).unwrap();
                for pair in checks[..count as usize*2].chunks_exact(2) {
                    let before=&flattened[pair[0] as usize];
                    let after=&flattened[pair[1] as usize];
                    let mut shape=before.shapes().unwrap().1.clone();
                    let id=after.source();
                    if before.destination()!=Some(id) {
                        match &mut shape {
                            Shape::Record(r)=>r.id=id,
                            Shape::Enum(e)=>e.id=id,
                            _=>{}
                        }
                    }
                    if shape.evolved(&after.shapes().unwrap().0,id,&mut Wire::default()).is_err() {
                        err.get_or_insert((*start_from,current));
                        break;
                    }
                }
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
    root=Path(__file__).parent
    body=(root/'adoption.rs').read_text().replace('// DECLARATION_LOAN',(root/'declaration.rs').read_text())
    return s[:s.index('impl AdoptOutcome')] + body
