from overlay import body, replace
from transaction import span

def install():
    f='hooks.rs'
    replace(f,'use super::*;', 'use super::*;\nuse exact_game_physics_sources::k as ps;')
    body(f,'fn pending(', 'ps::ps_ground(false,false).unwrap()')
    body(f,'fn depth(', 'ps::ps_depth(false,depth).unwrap()')
    body(f,'fn persistent(', 'ps::ps_persistent(false).unwrap()')
    for signature in ('wake','discover'):
        body(f,'fn '+signature+'(', 'match ps::ps_empty(8,0).unwrap(){0=>Ok(()),_=>unreachable!()}')
    for signature in ('reopened','reserve_roots','paths','name','retire'):
        body(f,'fn '+signature+'(', 'assert_eq!(ps::ps_empty(8,0).unwrap(),0)')
    for name,tag in [('swept',2),('retry',3),('invalid',4),('merge',10),('discontinuous',11)]:
        body(f,'fn '+name+'(', f'ps::ps_empty({tag},0).unwrap()!=0')
    for name,tag in [('surface_end',5),('root',12),('select',13)]:
        body(f,'fn '+name+'(', f'match ps::ps_empty({tag},0).unwrap(){{0=>None,_=>unreachable!()}}')
    body(f,'fn parts<', 'match ps::ps_empty(7,0).unwrap(){1=>ordinary,_=>unreachable!()}')
    body(f,'fn map_rows(', 'Ok(ps::ps_empty(1,manifolds).unwrap())')
    body(f,'fn scratch(', 'ps::ps_empty(0,0).unwrap()')
    body(f,'fn logical(', '''let subs=ps::ps_empty(6,((k.low_subshape as u64)<<32)|k.high_subshape as u64).unwrap();
        ManifoldKey{low_subshape:(subs>>32) as u32,high_subshape:subs as u32,..k}''')
    body(f,'fn resolve<', 'match ps::ps_empty(9,1).unwrap(){1=>(ends,k),_=>unreachable!()}')
    body(f,'fn base<', 'match ps::ps_empty(9,1).unwrap(){1=>d.body(k),_=>unreachable!()}')
    body(f,'fn shapes<','''let ids=[k.low,k.high];
        let low=ps::ps_ends(0).unwrap();
        let a=self.base(d,ids[low as usize-1]).unwrap();
        let high=ps::ps_ends(low).unwrap();
        let b=self.base(d,ids[high as usize-1]).unwrap();
        match ps::ps_ends(high).unwrap(){3=>self.resolve([a,b],k),_=>unreachable!()}''')
    f='contact_world.rs'
    replace(f,'use super::*;', '''use super::*;
use exact_game_physics_sources::k as ps;
fn moving(m:SourceMotion)->bool{
    let (tag,changed)=match m {
        SourceMotion::Fixed=>(0,false),
        SourceMotion::Advance{previous,current}=>(1,previous!=current),
        SourceMotion::Jump{..}=>(2,false),
    };
    ps::ps_moving(tag,changed).unwrap()
}
fn unique(a:&mut Vec<u32>){
    let n=ps::ps_unique(a).unwrap();
    a.truncate(n as usize);
}
fn logical(mut key:ManifoldKey,side:usize,slot:u32)->ManifoldKey{
    let bits=ps::ps_resolve(key.low_subshape,key.high_subshape,side as u32,slot).unwrap();
    key.low_subshape=(bits>>32) as u32;
    key.high_subshape=bits as u32;
    key
}''')
    span(f,'#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]','pub(super) struct Terrain', '''type Invalid=ps::PsInvalid;
fn invalid(rows:&[Invalid],k:ManifoldKey)->bool {
    ps::ps_invalid_hit(rows,encoded(k.low),encoded(k.high),k.low_subshape,k.high_subshape).unwrap()
}
''')
    span(f,'let key = EntityKey::from_entity(owner);','if wake {','''let (mode,slots)=match clear{
        Clear::None=>(0,[None;6]),
        Clear::All=>(1,[None;6]),
        Clear::Slots(s)=>(2,s),
    };
    let n=self.invalid.len();
    self.invalid.resize(n+6,Invalid::default());
    let written=ps::ps_invalidate(encoded(EntityKey::from_entity(owner)),encoded(p.id),mode,
        &slots.map(|s|s.map_or(1u64<<32,u64::from)),&mut self.invalid[n..]).unwrap();
    self.invalid.truncate(n+written as usize);
    ''')
    replace(f,'sort_unique(&mut self.invalid);','let live=ps::ps_invalid_order(&mut self.invalid).unwrap();self.invalid.truncate(live as usize);')
    span(f,'let other = if v.pair.low','previous.extend(','''let other=if v.low==v.owner{v.high}else{v.low};
        ''')
    replace(f,'d.incident(other.index)','d.incident((other>>32) as u32)')
    span(f,'if p.id.to_entity() == owner','let (mode,slots)=match clear','''let (other_on,other_touches)=p.collider.map_or((0,0),|c|(c.on,c.touches));
                    if !ps::ps_mark(p.id.to_entity()==owner,p.body.dynamic(),p.collider.is_some(),on,touches,
                        other_on,other_touches,b.intersects(&p.resting_bound(d.settings.unwrap().0.slop))).unwrap(){return;}
                    ''')
    replace(f,'if r.replaced || r.material_changed || matches!(s.motion, SourceMotion::Jump { .. }) {','''let mask=ps::ps_wake(r.replaced,r.material_changed,matches!(s.motion,SourceMotion::Jump{..}),matches!(s.motion,SourceMotion::Advance{previous,current} if previous!=current)).unwrap();
            if mask&1!=0 {''')
    replace(f,'if r.material_changed {','if mask&2==0 {')
    span(f,'if r.replaced\n','if let Some(extent) = s.receipt.extent() {','if mask&4!=0 {\n                ')
    replace(f,'if r.replaced || matches!(s.motion, SourceMotion::Jump { .. }) {','if mask&8!=0 {')
    replace(f,'sort_unique(&mut wakes);','unique(&mut wakes);')
    body(f,'fn pending(', 'ps::ps_ground(!self.invalid.is_empty(),self.attempt.revisions.iter().any(|r|moving(r.kept.motion))).unwrap()')
    span(f,'if end == 0 {','\n        }\n        (ends, k)','k=logical(k,end,0);')
    body(f,'fn depth(', 'ps::ps_depth(self.candidates.region(k).is_some_and(|r|r.3),depth).unwrap()')
    body(f,'fn persistent(', 'ps::ps_persistent(self.candidates.surface_pair(k).is_some()).unwrap()')
    span(f,'total\n                    .checked_add','\n            })','''let mut dst=[0];
                if ps::ps_map(total,r.kept.slots.rows(),&mut dst).unwrap(){Ok(dst[0])}
                else{Err(StepError::Overflow("source map rows"))}''')
    f='candidates.rs'
    span(f,'let height = (0..other.parts.len())','\n        }),','''let heights:Vec<_>=(0..other.parts.len()).map(|i|other.support_plane(i,body,Vec3::ZERO,axis)).collect();
            let mut result=[0.;3];
            ps::ps_lowest(up.x,up.y,up.z,&heights,&mut result).unwrap();
            result''')
    replace(f,'extra: Vec<(u32, Aabb)>,','extra:Vec<ps::PsTravel>,')
    replace(f,'grew: bool,','grew:[u32;1],')
    replace(f,'fn lowest(','''fn packed(a:Aabb)->[u32;6]{
        [a.min.x,a.min.y,a.min.z,a.max.x,a.max.y,a.max.z].map(f32::to_bits)
    }
    fn lowest(''')
    body(f,'fn bound(&self,','''let mut dst=[0;6];
        ps::ps_travel_bound(&self.extra,id,&packed(p.bound),&mut dst).unwrap();
        let [x,y,z,a,b,c]=dst.map(f32::from_bits);
        Aabb{min:Vec3::new(x,y,z),max:Vec3::new(a,b,c)}''')
    body(f,'pub fn paths(','''for &(id,path) in paths{
        let Some(p)=d.get(id) else{continue};
        let meets=self.bases.iter().any(|s|s.allows(p)&&s.bound.intersects(&path));
        self.extra.push(Default::default());
        let n=ps::ps_travel(id,&packed(p.bound),&packed(path),meets,&mut self.extra,&mut self.grew).unwrap();
        self.extra.truncate(n as usize);
    }''')
    replace(f,'let mut swept = Vec::new();','let mut swept=Vec::<u64>::new();')
    replace(f,'|e| swept.push((e, id))','|e| swept.extend([encoded(EntityKey::from_entity(e)),u64::from(id)])')
    replace(f,'swept.sort_unstable();','let mut order=vec![0;swept.len()/2]; ps::ps_pair_swaps(&mut swept,&mut order).unwrap();')
    span(f,'let advance = matches!(r.kept.motion','// A fixed or held prescribed', """let owner=src.id.to_entity();
            let (tag,changed)=match r.kept.motion{
                SourceMotion::Fixed=>(0,false),
                SourceMotion::Advance{previous,current}=>(1,previous!=current),
                SourceMotion::Jump{..}=>(2,false)
            };
            let select=|out:&mut [u32]| ps::ps_frontier(encoded(src.id),tag,changed,&movers,&swept,out).unwrap();
            let plan=select(&mut []);
            candidates.resize(plan as u32 as usize,0);
            if !candidates.is_empty(){select(&mut candidates);}
            if plan>>32!=0 {
                """)
    span(f,'if p.source == 0 {\n            ManifoldKey','\n    }\n    pub fn merge','logical(k,p.source,patch)')
    replace(f,'r.patch_slot == slot && r.slot != slot','ps::ps_peer(r.patch_slot,r.slot,slot).unwrap()')
    for buf in ('movers','candidates'): replace(f,f'sort_unique(&mut {buf});',f'unique(&mut {buf});')
    span(f,'if !src.allows(other)','self.prescribed.native(','''let action=ps::ps_candidate(src.allows(other),other.parts.len()!=0,self.base(other.id).is_some(),other.body.id==src.body.id,
                    src.bound.intersects(&bound),geo::terrain(other)).unwrap();
                if action==0{continue;}
                if action==2{
                    ''')
    span(f,'let slot = if i == 0 {','self.scratch.add(1, 256)?;', '''let n=if i==0{0}else{*next.get_or_insert_with(||r.names.after_patches(&r.kept.slots))};
                        let slot=ps::ps_region(i==0,patch_slot,n).unwrap();
                        if slot==u32::MAX{return Err(Refusal::local(4,owner,None,""));}
                        if i!=0{next=Some(slot+1);}
                        ''')
    f='prescribed.rs'
    span(f,'fn moving(m: SourceMotion)','fn material(', '')
    span(f,'let n =\n            u32::try_from(self.parts.len())','        Ok(())', """let mut dst=[ps::PsPolygon::default()];
        if !ps::ps_add_polygon(self.parts.len() as u64,a.id==self.pair.low,source,i,j,&mut dst).unwrap(){
            return Err(StepError::Overflow("source polygons").into());
        }
        let row=dst[0];
        let ends=[a,b];
        self.keys.push((row.key as usize,row.second as usize));
        self.parts.push(SurfacePair{
            ends:[ends[row.left as usize].clone(),ends[row.right as usize].clone()],
            subshapes:[row.low,row.high],
            surface:(row.surface!=2).then_some(row.surface as usize),
        });
""")
    span(f,'if i == j','let mut meeting = Meeting::new(p, q)?;', """let mut directions=[ps::PsDirection::default();2];
                let n=ps::ps_directions(i as u32,j as u32,p.body.id==q.body.id,p.allows(q),p.bound.intersects(&q.bound),moving(attempt.revisions[j].kept.motion),&mut directions).unwrap();
                if n==0{continue;}
                """)
    replace(f,'for (primary, second) in [(i, j), (j, i)] {',"""for direction in &directions[..n as usize] {
                    let (primary,second)=(direction.primary as usize,direction.second as usize);""")
    replace(f,'if (jump || volume && matches!(m, SourceMotion::Jump { .. }))','''let action=ps::ps_closed(jump,matches!(m,SourceMotion::Jump{..}),volume,primary<second).unwrap();
                                if action&1!=0''')
    replace(f,'if volume && primary < second {','if action&2!=0 {')
    # Preserve both entities when transporting an embedding refusal.
    import re
    from overlay import crate
    for name in ['prescribed.rs','candidates.rs']:
        p=crate/'src'/name
        s,n=re.subn(r'Refusal::Embedded \{\s*owner(?:: ([^,]+))?,\s*body: (.*?),\s*\}',
            lambda m:'Refusal::local(5,'+(m[1] or 'owner')+',Some('+m[2]+'),"")',p.read_text(),flags=re.S)
        assert n==(2 if name=='prescribed.rs' else 1)
        p.write_text(s)
    from overlay import root
    f='contact_world.rs'
    replace(f,'fn moving(m:',(root/'adapter/pairs.rs').read_text()+'\nfn moving(m:')
    body(f,'fn reopened(','''let n=required.len();
        required.resize(n+frontier.len()-before,0);
        ps::ps_reopen(frontier,before.try_into().unwrap(),&mut required[n..]).unwrap();''')
    replace(f,'k.low_subshape < u32::MAX - 1 && v.holds(k)','ps::ps_retire(k.low_subshape,invalid(std::slice::from_ref(&v),k)).unwrap()')
    f='candidates.rs'
    replace(f,'bases: Vec<Proxy>,','''bases:Vec<Proxy>,roots:Vec<(u32,usize)>,root_ids:Vec<u32>,owners:Vec<u64>,pair_words:Vec<u64>,''')
    replace(f,'regions: Vec<Region>,','regions: Vec<Region>, slots:Vec<u32>,')
    replace(f,'regions: Vec::new(),','regions: Vec::new(),slots:Vec::new(),')
    replace(f,'let mut implicit = 0u64;', 'let mut admission=[0u64;3];')
    span(f,'capacity(\n                "max_entity_slots",','let body = d.body(root)', '''match ps::ps_prepare_one(b.collider.index,root.index,limit.into(),
                d.body(EntityKey::from_entity(b.collider)).is_some_and(|p|p.collider.is_some()),
                d.body(root).is_some(),&mut admission).unwrap() {
                1=>return Err(StepError::Capacity{field:"max_entity_slots",required:admission[1],limit:admission[2]}),
                2=>extra_roots.push(encoded(root)),
                _=>{}
            }
            ''')
    span(f,'sort_unique(&mut extra_roots);','Ok(())', '''let mut order=vec![0;extra_roots.len()];
        let status=ps::ps_prepared(&extra_roots,d.bodies as u64,d.colliders as u64,
            limits.max_bodies.into(),limits.max_colliders.into(),&mut order,&mut admission).unwrap();
        if status!=0 {
            return Err(StepError::Capacity{field:if status==1{"max_bodies"}else{"max_colliders"},
                required:admission[1],limit:admission[2]});
        }
        self.owners=self.bases.iter().map(|p|encoded(p.id)).collect();
        self.roots=self.bases.iter().enumerate().map(|(i,p)|(p.body.id.index,i)).collect();
        order_rows(&mut self.roots,|&(id,_)|[u64::from(id),0]);
        self.root_ids=self.roots.iter().map(|r|r.0).collect();''')
    replace(f,'self.pairs.clear();','self.pairs.clear();self.pair_words.clear();')
    body(f,'fn pair(&self,','self.pairs.get(ps::ps_pair_index(&self.pair_words,encoded(p.low),encoded(p.high)).unwrap() as usize)')
    body(f,'fn retry(', 'ps::ps_retry(&mut self.grew).unwrap()')
    body(f,'fn root(','''let i=ps::ps_first(&self.root_ids,id).unwrap() as usize;
        self.roots.get(i).map(|&(_,j)|&self.bases[j])''')
    body(f,'fn base(','''self.bases.get(ps::ps_lookup(&self.owners,encoded(id)).unwrap() as usize)''')
    replace(f,'self.pairs.sort_unstable_by_key(|p| p.pair);','self.pair_words=order_rows(&mut self.pairs,|p|pair_keys(p.pair));')
    replace(f,'candidate.regions.sort_unstable_by_key(|r| r.slot);','order_rows(&mut candidate.regions,|r|[u64::from(r.slot),0]);candidate.slots=candidate.regions.iter().map(|r|r.slot).collect();')
    replace(f,'candidate.keys.sort_unstable();','order_rows(&mut candidate.keys,|&(a,b)|[a as u64,b as u64]);')
    span(f,'let r = p\n            .regions','Some((p.source, &r.proxy', '''let ids=&p.slots;
        let r=p.regions.get(ps::ps_first(ids,slot).unwrap() as usize)?;
        ''')
    replace(f,'let i = p.regions.binary_search_by_key(&slot, |r| r.slot).ok()?;', '''let ids=&p.slots;
        let i=ps::ps_first(ids,slot).unwrap() as usize;
        p.regions.get(i)?;''')
    replace(f,'let Ok(i) = p.regions.binary_search_by_key(&slot, |r| r.slot) else {','''let ids=&p.slots;
        let i=ps::ps_first(ids,slot).unwrap() as usize;
        if i==ids.len(){''')
    f='prescribed.rs'
    body(f,'fn pair(&self,','self.0.get(pair_row(&self.0,p,|r|r.pair))')
    body(f,'pub fn publish(','''order_rows(&mut self.0,|m|pair_keys(m.pair));
        for m in &self.0{
            let ids=m.parts[0].ends.each_ref().map(|p|p.body.id.index);
            let mut row=[0;2];
            let n=ps::ps_supports(m.parts.len() as u64,ids[0],ids[1],&mut row).unwrap();
            tested.push(m.pair);
            required.extend_from_slice(&row[..n as usize]);
        }''')
    replace(f,'if !meeting.parts.is_empty() {','if ps::ps_supports(meeting.parts.len() as u64,0,0,&mut [0;2]).unwrap()!=0 {')
