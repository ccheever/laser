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
fn path_ids(m:&Migrations)->&[u64] {&m.pairs}
fn chain_ids(r: crate::ks::GcSavesRoute) -> (Identity,Identity) {
    (Identity{logic:r.from_logic,content:r.from_content},
     Identity{logic:r.to_logic,content:r.to_content})
}
'''
    s=replace(s,'#[derive(Clone)]\npub(crate) struct Migrations', '#[derive(Clone)]\npub(crate) struct LoadHook',
              Path(__file__).with_name('registration.rs').read_text())
    for _ in range(2):
        s=replace(s,'            .unwrap_or(Migrations {','            });',
                  '            .unwrap_or_else(|| { Migrations::new(current)\n')
    s=replace(s,'        if !(current == migrations.current','        self.install_migrations(migrations)',"""
        migrations.append(old,current,steps);
""")
    s=s.replace('migrations.paths.push((*start_from, flattened));','migrations.append(*start_from,current,flattened);')
    s=s.replace('migrations.invalid_chain = err;', 'migrations.registry.hook.invalid_chain=err.is_some(); migrations.invalid_chain=err;')
    s=s.replace('m.fault = fault as u8 + 1;', 'm.registry.hook.fault=fault as u32+1;')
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
        decision(self.load_hook.as_ref().map(|m|m.definition()),saved,current).accepted
''')
    s=replace(s,'        self.load_hook\n            .iter()','    }\n    /// The build identity','''
        self.load_hook.iter().flat_map(|m|m.definition().listed()).map(as_identity)
''')
    s=replace(s,'        self.load_hook\n            .as_ref()\n            .map(|m| m.definition())\n            .filter','    }\n    /// Breaks migration','''
        let m=self.load_hook.as_ref()?.definition();
        let reply=decision(Some(m),saved,m.current);
        reply.continued.then(||as_identity(reply.target))
''')
    s=replace(s,'type PrepareLoad = fn(', 'macro_rules! refusals',Path(__file__).with_name('continuation.rs').read_text())
    s=replace(s,'type Prepare =','#[derive(Clone)]','')
    s=replace(s,'            load: |bytes, calls, schema, fault, hier, source|','            accepts: |sim, saved, current|','')
    s=s.replace('    pub(super) load: PrepareLoad,','')
    s=s.replace('Some((prepare::<false>, &mut work))','Some((2, &mut work))')
    s=s.replace('Some((prepare::<true>, &mut report))','Some((1, &mut report))')
    s=s.replace('if let Some((old, current)) = m.invalid {','''
                let code=crate::ks::gc_saves_check_hook(&load_hook(Some(m))).unwrap();
                if code==138 {
                    let old=Identity{logic:m.registry.bad_logic,content:m.registry.bad_content};
                    let current=Identity{logic:m.registry.target_logic,content:m.registry.target_content};''')
    s=s.replace('if let Some((from, to)) = m.invalid_chain {','''if code==139 {
                    let (from,to)=m.invalid_chain.unwrap();''')
    s=s.replace('    fault: u8,\n) -> Result<Vec<u8>, LoadError>', '''    fault: u8,
    hook:&crate::ks::GcLoadHook,
    request:&crate::ks::GcLoadStep,
) -> Result<Vec<u8>, LoadError>''')
    return s


def adopt(s):
    root=Path(__file__).parent
    body=(root/'adoption.rs').read_text().replace('// DECLARATION_LOAN',(root/'declaration.rs').read_text())
    return s[:s.index('impl AdoptOutcome')] + body
