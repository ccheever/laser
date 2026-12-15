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
    for name in ('binding','motion'):
        body(f,'pub fn '+name+'(&self)',f"""match (self.tag(),self) {{
            (0,Self::TileSource(s))=>s.{name}(),(1,Self::HeightSource(s))=>s.{name}(),
            (2,Self::Tiles{{{name},..}})|(3,Self::Heights{{{name},..}})=>*{name},
            _=>unreachable!()
        }}""")

    body(f,'pub fn binding(\n    w:',(root/'adapter/binding.rs').read_text())
    span(f,'fn within(', '/// Check the declared','')
    body(f,'pub fn revise(',(root/'adapter/revise.rs').read_text())
    body(f,'pub fn commit(',(root/'adapter/publish.rs').read_text())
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
    body(f,'pub fn register(','''match k::ps_register(super::SOURCE_PLANAR).unwrap(){
        1=>register_kind::<rigid::TileReceipt>(r), 3=>install::<Receipt>(r), _=>unreachable!()
    }''')
    body(f,'fn install<','''let mut r=r;
        let mut done=0;
        loop {
            done=k::ps_install(done).unwrap();
            r=match done {
                1=>super::register(r),2=>R::Store::register(r),
                3=>r.capability(None,|_|Box::new(Kernel{step:step_kind::<R>,#[cfg(test)] fault:None})),
                0=>return r,_=>unreachable!()
            };
        }''')
    body(f,'fn step_kind<',(root/'adapter/tier.rs').read_text())
    body(f,'fn name(','''match k::ps_kernel(0).unwrap(){1=>"rigid sources",_=>unreachable!()}''')
    body(f,'fn checkpoint_cost(','''exact_game_core::Cost::Bytes(k::ps_kernel(1).unwrap().into())''')
    body(f,'fn checkpoint(','''match k::ps_kernel(2).unwrap(){1=>Box::new(()),_=>unreachable!()}''')
    for i,name in enumerate(['restore','save','load'],3):
        body(f,'fn '+name+'(',f'assert_eq!(k::ps_kernel({i}).unwrap(),0);'+('Ok(())' if name=='load' else ''))
