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
    body(f,'fn encode(&self, w:', '''let mut phase=0;
        loop{
            phase=k::ps_field(phase,true).unwrap();
            match phase{
                1=>self.receipt.encode(w),2=>self.binding.encode(w),
                3=>self.motion.encode(w),4=>self.slots.encode(w),
                5=>break,_=>unreachable!()
            }
        }''')
    body(f,'fn decode(r:',(root/'adapter/kept.rs').read_text())
    span(f,'if previous.is_some_and','return Err(DecodeError::Invalid', '''let (mut phase,mut ok,mut receipt)=(0,true,0);
            loop{
                phase=k::ps_validate(phase,previous.is_some(),previous.map_or(0,entity),entity(owner),receipt,ok).unwrap();
                match phase{
                    1=>receipt=entity(s.receipt.owner()),
                    2=>ok=s.motion.check(owner).is_ok(),
                    3=>ok=s.slots.valid(owner),
                    0|4=>break,_=>unreachable!()
                }
            }
            if phase==0 {
                ''')
    span(f,'self.entries()\n                        .binary_search_by_key','\n                }','''let rows=self.entries();
                    let n=u32::try_from(rows.len()).unwrap();
                    let mut pos=[0,n,n/2,n];
                    while pos[0]<pos[1]{
                        let a=entity(rows[pos[2] as usize].binding.collider);
                        if !k::ps_seek(entity(owner),0,a,0,&mut pos).unwrap(){break;}
                    }
                    rows.get(pos[3] as usize).map(|s|&s.receipt)''')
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
