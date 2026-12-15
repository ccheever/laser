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
    replace('lib.rs','mod saved;', '''fn entity(e:Entity)->u64{(u64::from(e.index)<<32)|u64::from(e.generation)}
impl Input<'_>{
    fn tag(&self)->u32{
        match self {Self::TileSource(_)=>0,Self::HeightSource(_)=>1,Self::Tiles{..}=>2,Self::Heights{..}=>3}
    }
}
mod saved;''')
    f='revise.rs'
    body(f,'pub fn binding(\n    w:',(root/'adapter/binding.rs').read_text())
    span(f,'fn within(', '/// Check the declared','')
    replace(f,'let mut order: Vec<_> = inputs','let owners:Vec<_>=was.iter().map(|s|entity(s.binding.collider)).collect();\n        let unordered: Vec<_> = inputs')
    span(f,'let previous = was','(idx, binding, input.motion()', '''let previous=was.get(k::ps_lookup(&owners,entity(binding.collider)).unwrap() as usize);
                ''')
    replace(f,'order.sort_unstable_by_key(|(_, b, _, _)| b.collider);','''let keys:Vec<_>=unordered.iter().map(|r|entity(r.1.collider)).collect();
        let mut indices=vec![0;keys.len()];
        k::ps_order(&keys,&mut indices).unwrap();
        let order:Vec<_>=indices.into_iter().map(|i|unordered[i as usize]).collect();''')
    replace(f,'motion.placement(Endpoint::Start) != k.motion.placement(Endpoint::End)',
        '!k::ps_continuous(&windows::motion(k.motion,false),&windows::motion(motion,false)).unwrap()')
    replace(f,'!within(b.min, 1048576.) || !within(b.max, 1048576.)','!k::ps_domain(&windows::bounds(b)).unwrap()')
    span(f,'let replaced = !known','let stale = changes','''let flags=k::ps_revision(known,previous.is_some(),
                previous.is_some_and(|p|p.binding.root==binding.root),
                previous.is_some_and(|p|p.binding==saved),
                previous.is_some_and(|p|p.motion==motion),
                visits,budget.used(Charge::Visits)).unwrap();
            let replaced=flags&1!=0;
            let material_changed=flags&2!=0;
            let slots=if replaced { Slots::default() } else { previous.unwrap().slots.clone() };
            if flags&4!=0 {receipt=previous.unwrap().receipt.clone();}
            dirty|=flags&8!=0;
            ''')
    replace(f,'wake || !patches[1 - i].contains(&Some(*p))',
        'k::ps_stale(wake,&p.words(),&patches[1-i].iter().flatten().flat_map(|q|q.words()).collect::<Vec<_>>()).unwrap()')
    span(f,'let removed = was','Ok(Self {','''let keys:Vec<_>=revisions.iter().map(|r|entity(r.kept.binding.collider)).collect();
        let removed=was.iter().filter(|p|k::ps_lookup(&keys,entity(p.binding.collider)).unwrap() as usize==keys.len()).cloned().collect();
        ''')
    replace(f,'self.dirty || w.try_resource::<R::Store>().is_none()', 'k::ps_commit(self.dirty,w.try_resource::<R::Store>().is_some()).unwrap()')
    replace(f,'Charge, Endpoint, Window','Charge, Window')
    f='kind.rs'
    replace(f,'.filter(|r| r.owner() == owner)', '.filter(|r| k::ps_provenance(entity(owner),entity(r.owner()),true).unwrap())')
    for name,mask,reason,concrete in [('TileReceipt',1,'height source outside tile registration','Tiles'),('HeightReceipt',2,'tile source outside height registration','Heights')]:
        replace(f,'match input {\n            Input::'+concrete[:-1]+'Source(s)',f'''if k::ps_kind({mask},input.tag(),if was.is_some(){{{mask}}}else{{0}}).unwrap()==0{{return Err(Refusal::Binding{{owner,reason:"{reason}"}})}}
        match input {{
            Input::{concrete[:-1]}Source(s)''')
        replace(f,'if let Input::'+concrete+' {',f'if !k::ps_settle({mask},input.tag()).unwrap(){{return;}}\n        if let Input::{concrete} {{')
        replace(f,'_ => Err(Refusal::Binding {\n                owner,\n                reason: "'+reason+'",\n            }),','_ => unreachable!(),')
    replace(f,'match input {\n            Input::Tiles { .. } | Input::TileSource(_) => {','''let old=match was{None=>0,Some(Self::Tiles{..})=>1,Some(Self::Heights{..})=>2};
        let route=k::ps_kind(3,input.tag(),old).unwrap();
        let was=was.filter(|_|route&4!=0);
        match route&3 {
            1 => {''')
    replace(f,'Input::Heights { .. } | Input::HeightSource(_) => {','_ => {')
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
