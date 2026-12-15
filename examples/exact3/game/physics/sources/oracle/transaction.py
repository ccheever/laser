from overlay import body, replace, root, crate

def span(file,start,end,code):
    path=crate/'src'/file
    s=path.read_text()
    i=s.index(start)
    j=s.index(end,i+len(start))
    path.write_text(s[:i]+code+s[j:])

def install():
    for f in ['vector','motion','bounds','pose']:
        replace('windows.rs','\nfn '+f+'(', '\npub(crate) fn '+f+'(')
    replace('lib.rs','mod saved;', (root/'adapter/interface.rs').read_text()+'\nmod saved;')
    replace('lib.rs','Self::Source(e)','Self::foreign(Some(e),None)')
    replace('lib.rs','Self::Physics(e)','Self::foreign(None,Some(e))')
    f='revise.rs'
    body(f,'pub fn binding(\n    w:',(root/'adapter/binding.rs').read_text())
    span(f,'fn within(', '/// Check the declared','')
    body(f,'pub fn revise(',(root/'adapter/revise.rs').read_text())
    replace(f,'self.dirty || w.try_resource::<R::Store>().is_none()', 'k::ps_commit(self.dirty,w.try_resource::<R::Store>().is_some()).unwrap()')
    replace(f,'Charge, Endpoint, Window','Charge, Window')
    f=crate/'src/kind.rs'
    f.write_text(f.read_text().split('fn read<',1)[0]+(root/'adapter/kind.rs').read_text())
    f='saved.rs'
    span(f,'if previous.is_some_and','return Err(DecodeError::Invalid', '''if !k::ps_saved(previous.is_some(),previous.map_or(0,entity),entity(owner),entity(s.receipt.owner()),
                s.motion.check(owner).is_ok(),s.slots.valid(owner)).unwrap() {
                ''')
    span(f,'self.entries()\n                        .binary_search_by_key','\n                }','''let keys:Vec<_>=self.entries().iter().map(|s|entity(s.binding.collider)).collect();
                    self.entries().get(k::ps_lookup(&keys,entity(owner)).unwrap() as usize).map(|s|&s.receipt)''')
    f='tier.rs'
    replace(f,'if super::SOURCE_PLANAR {','if k::ps_register(super::SOURCE_PLANAR).unwrap()==1 {')
    span(f,'let result = super::source_geometry::run','    attempt.commit','''let result=super::source_geometry::run(w,&mut terrain);
    let result=match k::ps_step(result.is_ok(),terrain.error.is_some()).unwrap(){
        0=>result.unwrap(),
        1=>return Err(terrain.error.unwrap()),
        _=>return Err(Refusal::Physics(result.unwrap_err())),
    };
''')
