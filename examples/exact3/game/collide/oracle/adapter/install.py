dependent='exact-game-rigid-source'
p=src/'source.rs'
t=p.read_text()
for method,code in [
    ('cell','Part(port_ffi::co_part_cell(x as u32,y as u32).unwrap())'),
    ('index','Part(port_ffi::co_part_index(i).unwrap())'),
    ('as_cell','let xy=port_ffi::co_part_as_cell(self.0).unwrap(); [(xy>>32) as i32,xy as i32]'),
    ('as_index','port_ffi::co_part_as_index(self.0).unwrap()'),
    ('bits','port_ffi::co_part_bits(self.0).unwrap()')]:
    t=body(t,'pub fn '+method+'(',code)
p.write_text(t)
p=src/'pair.rs'
t=body(p.read_text(),'pub fn overlaps(','pair_k(a,b,W::ZERO,0,0,&mut [0;8])==1')
t=body(t,'fn search(','''let mut dst=[0;8];
let rc=pair_k(a,b,motion,steps,1,&mut dst);
let [t,depth,x,y,z,nx,ny,nz]=dst.map(f64::from_bits);
(rc!=0).then_some(Found{t,point:W::new(x,y,z),normal:W::new(nx,ny,nz),depth,exhausted:rc>1,exact:rc!=2})''')
t=t.replace('let unit = finite(direction).then(|| W::of(direction).unit()).flatten();','''let mut xyz=[direction.x,direction.y,direction.z].map(|x|(x as f64).to_bits());
let unit=(finite(direction) && port_ffi::co_ray_direction(&mut xyz).unwrap()).then(||{
    let [x,y,z]=xyz.map(f64::from_bits);W::new(x,y,z)
});''')
p.write_text(t+Path('oracle/adapter/pair.rs').read_text())
p=src/'wide.rs'
t=body(p.read_text(),'pub fn below(','f32::from_bits(port_ffi::co_outward(x.to_bits(),false).unwrap())')
p.write_text(body(t,'pub fn above(','f32::from_bits(port_ffi::co_outward(x.to_bits(),true).unwrap())'))
p=src/'placed.rs'
t=body(p.read_text(),'pub(crate) fn place(',Path('oracle/adapter/place.rs').read_text())
t=body(t,'pub fn bounds(','''let mut dst=[0;6];
assert!(port_ffi::co_limits(&crate::pair::pack(self),&mut dst).unwrap());
let [a,b,c,d,e,f]=dst.map(f64::from_bits);
(W::new(a,b,c),W::new(d,e,f))''')
t=body(t,'pub(crate) fn extent(','''let (t,q,s)=(pose.translation,pose.rotation,pose.scale);
let mut dst=[0;3];
assert!(port_ffi::co_extent(&crate::pair::pack(placed),&[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits),seeds,&mut dst).unwrap());
let [x,y,z]=dst.map(f32::from_bits);
Vec3::new(x,y,z)''')
p.write_text(t)
p=src/'contact.rs'
t=body(p.read_text(),'pub fn new(a: Entity','''let (low,high)=match port_ffi::co_pair_order(contact_key(a),contact_key(b)).unwrap(){
    0=>(a,b),1=>(b,a),_=>crate::refusal::contact_self(a.index,a.generation)
};
Contact{low,high,phase}''')
t=body(t,'fn sorted(','''let mut rows=contact_rows(&list);
let rc=port_ffi::co_contacts(&mut rows,true,cfg!(debug_assertions)&&_by_phase).unwrap();
let entity=|v:u64|Entity{index:(v>>32) as u32,generation:v as u32};
for (c,r) in list.iter_mut().zip(rows.chunks_exact(3)){
    *c=Contact{low:entity(r[0]),high:entity(r[1]),phase:if r[2]==0{Phase::Began}else{Phase::Ended}};
}
if rc!=0 {
    let a=list[rc as usize-1];
    let tag=if a.phase==Phase::Began{"Began"}else{"Ended"};
    crate::refusal::contact_repeat(a.low.index,a.low.generation,a.high.index,a.high.generation,tag);
}
Contacts(list)''')
a=t.index('        let mut previous')
b=t.index('        Ok(Self(events))',a)
t=t[:a]+'''        if port_ffi::co_contacts(&mut contact_rows(&events),false,false).unwrap()!=0{
            return Err(DecodeError::Invalid{at,what:"expected ordered contact transitions"});
        }
'''+t[b:]
p.write_text(t+Path('oracle/adapter/contact.rs').read_text())
p=src/'world.rs'
t=body(p.read_text(),'pub fn allows(','''port_ffi::co_allows(self.except==Some(entity),self.layers,layers,sensor,self.sensors,self.unlayered,0).unwrap()''')
t=body(t,'pub fn order(','''let key=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
match port_ffi::co_order(self.distance.to_bits(),other.distance.to_bits(),key(self.entity),key(other.entity),
    self.part.is_some(),other.part.is_some(),self.part.map_or(0,crate::Part::bits),other.part.map_or(0,crate::Part::bits)).unwrap(){
    0=>Ordering::Less,1=>Ordering::Equal,_=>Ordering::Greater
}''')
a=t.index('        let sensors = always')
b=t.index('        self.work.bump',a)
t=t[:a]+'''        let seen=port_ffi::co_allows(false,filter.layers,collider.on,collider.sensor,always||filter.sensors,filter.unlayered,self.seeds()).unwrap();
'''+t[b:]
p.write_text(t.replace('if requests != results','if port_ffi::co_batch(requests as u64,results as u64).unwrap()!=0'))
p=src/'pair.rs'
t=p.read_text()
a=t.index('    if !finite(origin)')
b=t.index('    let mut xyz=',a)
t=t[:a]+t[b:]
t=t.replace('unit.unwrap_or_else(|| crate::refusal::ray_direction(direction.x, direction.y, direction.z))','''match port_ffi::co_ray_check(origin.x.to_bits(),origin.y.to_bits(),origin.z.to_bits(),max.to_bits(),unit.is_some()).unwrap(){
    0=>unit.unwrap(),308=>crate::refusal::ray_origin(origin.x,origin.y,origin.z),
    309=>crate::refusal::ray_max(max),_=>crate::refusal::ray_direction(direction.x,direction.y,direction.z)
}''')
p.write_text(t)
# Pair dispatch lives in K. The only Rust Facets implementor is this
# immutable marker. The erased trait would make Placed !RefUnwindSafe.
p=src/'near.rs'
p.write_text(p.read_text().replace("&'static dyn Facets","&'static Triangles"))
