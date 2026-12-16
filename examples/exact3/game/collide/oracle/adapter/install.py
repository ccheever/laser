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
p.write_text(t+"\nimpl Part {pub(crate) fn from_bits(bits:u64)->Self{Self(bits)}}\n")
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
p=src/'source.rs'
t=body(p.read_text(),'fn triangles(','''let o=self.origin;
let h=&self.height;
let a=[o.x,o.z,self.spacing,h([i,j]),h([i+1,j]),h([i+1,j+1]),h([i,j+1])].map(f32::to_bits);
let mut raw=[0;18];
assert!(port_ffi::co_triangles(i,j,&a,self.seeds,&mut raw).unwrap());
let data=raw.map(f64::from_bits);
let at=|n:usize|W::new(data[n],data[n+1],data[n+2]);
[0,9].map(|n|Placed::of(Core::Triangle([at(n),at(n+3),at(n+6)],near::Facet(&near::Triangles)),0.,self.seeds))''')
t=body(t,'fn cells(','''let range=|lo:f64,hi:f64,o:f32,k:usize|port_ffi::co_range(lo.to_bits(),hi.to_bits(),o.to_bits(),self.spacing.to_bits(),self.min[k],self.max[k],self.seeds).unwrap();
let x=range(lo.x,hi.x,self.origin.x,0);
let z=range(lo.z,hi.z,self.origin.z,1);
assert!(port_ffi::co_cells(x,z).unwrap(),"a test past 65536 cells: shorten it");
for j in ((z>>32) as i32)..=(z as i32) {
    for i in ((x>>32) as i32)..=(x as i32){each([i,j]);}
}''')
a=t.index('        let kept = kept.filter')
b=t.index('        if !held {',a)
t=t[:a]+'''        let old=kept.map(|g|&g.key);
        let status=port_ffi::co_compare_grid(&[old.copied().unwrap_or_default()],&[key],old.is_some(),self.seeds,seen.is_some()).unwrap();
        let held=status!=0;
        #[cfg(debug_assertions)]
        if status==2 {self.audit(&mut kept.unwrap().audit.borrow_mut());}
'''+t[b:]
t=body(t,'fn audit(','''let [x,z]=self.min;
let window=port_ffi::co_window(x,z,self.max[0],self.max[1],audit.next,self.seeds).unwrap();
if window.code==0{return}
assert_ne!(window.code,2,"attempt to multiply with overflow");
let mut start=window.start;
let mut state=[0;6];
let mut coords=[0;4096];
let mut heights=[0;4096];
let digest=loop {
    let n=port_ffi::co_samples(x,z,window.width,start,window.last,&mut coords).unwrap() as usize;
    for (dst,&k) in heights.iter_mut().zip(&coords[..n]) {
        *dst=(self.height)([(k>>32) as i32,k as i32]).to_bits();
    }
    let value=port_ffi::co_digest(&heights[..n],self.seeds,start==window.start,&mut state).unwrap();
    if window.last-start<n as u64{break value}
    start+=n as u64;
};
let slot=usize::try_from(window.slot).unwrap();
if audit.read.len()<=slot {audit.read.resize(slot+1,Default::default());}
// Window the loan, not the address space of the audit history.
let base=slot & !0xffff;
if port_ffi::co_observe(&mut audit.read[base..][..(slot-base+1)],(slot-base) as u32,digest).unwrap()==319 {
    crate::refusal::heights_changed(self.owner,self.version)
}
audit.next=window.next;''')
p.write_text(t)
p=src/'lib.rs'
t=p.read_text().replace('if since == Some(now) {','let plan=port_ffi::co_refresh(since.is_some(),since==Some(now),seeds).unwrap();\n    if plan==0 {')
t=t.replace('match since.filter(|_| !every)','match since.filter(|_| plan==1)')
t=t.replace('Vec<Option<Entity>>','Vec<port_ffi::CoOwner>').replace('read: Vec<Entity>', 'read: Vec<u64>')
a=t.index('    if owners.len() <= index')
b=t.index('        if w.remove::<Extent>',a)
t=t[:a]+'''    if owners.len()<=index { owners.resize(index+1,port_ffi::CoOwner::default()); }
    let alive=w.alive(e);
    let collider=alive.then(||w.get::<Collider>(e).map(|c|*c)).flatten();
    let row=alive.then(||w.get::<WorldPose>(e).map(|p|*p)).flatten();
    let action=port_ffi::co_update(owners,e.index,e.generation,alive,collider.is_some(),row.is_some(),
        alive && w.has::<Derived>(e),alive && w.has::<WorldMatrix>(e),seeds).unwrap();
    if action&2!=0 {
'''+t[b:]
t=t.replace('        return;\n    };\n    owners[index] = Some(e);\n    if w.has::<WorldMatrix>(e) {','''    }
    if action&12==0{return}
    let (collider,row)=(collider.unwrap(),row.unwrap());
    if action&8!=0 {''')
a=t.index('    let every = has(seeds, Seed::ExtentEveryAsk);',t.index('fn derive('))
b=t.index('        engine::insert(w, key, e, Derived);',a)
t=t[:a]+'''    let old=w.get::<Layers>(e).map(|l|l.0);
    let update=port_ffi::co_publish(collider.on,w.get::<Extent>(e).as_deref()==Some(&extent),old.is_some(),old.unwrap_or(0),spatial::offsets(w)&&w.has::<Offset>(e),seeds).unwrap();
    if update&1!=0 {w.insert(e,extent);work.bump(|c|c.extents+=1);}
    if update&2!=0 {w.insert(e,Layers(collider.on));work.bump(|c|c.layers+=1);}
    if update&4!=0 {w.remove::<Layers>(e);work.bump(|c|c.layers+=1);}
    if update&8!=0 {w.remove::<Offset>(e);work.bump(|c|c.extents+=1);}
    if action&16!=0 {
'''+t[b:]
p.write_text(t)
# Strip the reference narrow phase from the overlay completely. Only ABI
# representations and the test's constructor marker are needed.
p=src/'near.rs'
t=p.read_text()
p.write_text(t[:t.index('/// The nearest points of two cores, the first')]+t[t.index('/// The tests of a triangle core'):t.index('/// The tests of a triangle, which')]+'''pub(crate) struct Triangles;
'''+t[t.index('#[cfg(test)]'):])
p=src/'placed.rs'
t=p.read_text()
p.write_text(t[:t.index('    /// The shape moved by')]+t[t.index('\n}',t.index('    /// The shape moved by')):])
p=src/'pair.rs'
t=p.read_text().replace('use crate::near::{depth, near, Core, Near};','use crate::near::Core;')
for lo,hi in [('/// The tolerance a sweep stops','/// What a sweep found'),('/// The unit direction from the second','/// A sweep\'s motion in wide'),('/// The point of `b`\'s surface','/// Where a ray from')]:
    t=t[:t.index(lo)]+t[t.index(hi):]
t=body(t,'pub(crate) fn check_motion(','''if port_ffi::co_motion(motion.x.to_bits(),motion.y.to_bits(),motion.z.to_bits()).unwrap()!=0{
    crate::refusal::sweep_motion(motion.x,motion.y,motion.z);
}
W::of(motion)''')
t=body(t,'pub fn touch(','''let p=self.point;
let n=self.normal;
let mut dst=[0;8];
assert!(port_ffi::co_touch(&[self.t,self.depth,p.x,p.y,p.z,n.x,n.y,n.z].map(f64::to_bits),&mut dst).unwrap());
let [distance,depth,x,y,z,a,b,c]=dst.map(f32::from_bits);
Touch{distance,depth,point:Vec3::new(x,y,z),normal:Vec3::new(a,b,c),exact:self.exact}''')
t=body(t,'pub(crate) fn cast(','''let point=Placed::of(Core::Point(W::of(origin)),0.0,b.seeds());
let mut dst=[0;8];
let rc=port_ffi::co_pair(&pack(&point),&pack(b),&[dir.x,dir.y,dir.z,max as f64].map(f64::to_bits),b.seeds(),steps,2,&mut dst).unwrap();
assert!(rc<=3);
let [t,depth,x,y,z,nx,ny,nz]=dst.map(f64::from_bits);
(rc!=0).then_some(Found{t,point:W::new(x,y,z),normal:W::new(nx,ny,nz),depth,exhausted:rc>1,exact:rc!=2})''')
t=body(t,'pub(crate) fn swept_bounds(','''let mut dst=[0;6];
assert!(port_ffi::co_swept_bounds(&pack(self),&[motion.x,motion.y,motion.z].map(f64::to_bits),&mut dst).unwrap());
let [a,b,c,d,e,f]=dst.map(f64::from_bits);
(W::new(a,b,c),W::new(d,e,f))''')
t=t.replace('finite(direction) && port_ffi::co_ray_direction','port_ffi::co_ray_direction')
p.write_text(t)

p=src/'refusal.rs'
t=p.read_text().replace('raise($code, vec![$($arg.into()),*]);','{let args=vec![$($arg.into()),*];raise(diagnostic(stringify!($name),args.len()),args);}')
t=t.replace('Fragment::new(format!($message), $code, vec![$($arg.into()),*])','{let text=format!($message);let args=vec![$($arg.into()),*];Fragment::new(text,diagnostic(stringify!($name),args.len()),args)}')
t=t.replace('Fragment::delivery($code, vec![$($arg.into()),*])','{let args=vec![$($arg.into()),*];Fragment::delivery(diagnostic(stringify!($name),args.len()),args)}')
t=t.replace('panic!($message);','panic!("{}",render(stringify!($name),&[$((&$arg,&$arg)),*]));')
t=t.replace('let text=format!($message);','let text=render(stringify!($name),&[$((&$arg,&$arg)),*]);')
p.write_text(t+Path('oracle/adapter/diagnostic.rs').read_text())
p=src/'wide.rs'
t=p.read_text()
t=t[:t.index('/// A list of at most')]+t[t.index('/// The greatest'):]
t=body(t,'pub fn of(','''let mut dst=[0;3];
let [x,y,z]=[v.x,v.y,v.z].map(|n|n.to_bits() as u64);
assert!(port_ffi::co_wide(15,&[x,y,z,0,0,0],0,&mut dst).unwrap());
let [x,y,z]=dst.map(f64::from_bits);
W::new(x,y,z)''')
t=body(t,'pub fn narrow(','''let [x,y,z]=self.call(14,W::ZERO,0).unwrap().map(|n|f32::from_bits(n as u32));
Vec3::new(x,y,z)''')
for op,method in enumerate(['at','dot','length','most','cross','abs','max','min','unit','across','add','sub','neg','mul']):
    arg='o' if op in [1,4,6,7,10,11] else ('W::new(k,0.,0.)' if op==13 else 'W::ZERO')
    index='i as u64' if op==0 else '0'
    call=f'self.call({op},{arg},{index})'
    if op<4:code=f'f64::from_bits({call}.unwrap()[0])'
    else:
        code=call+'.map(|bits|{let [x,y,z]=bits.map(f64::from_bits);W::new(x,y,z)})'
        if op!=8:code+='.unwrap()'
    t=body(t,'fn '+method+'(',code)
p.write_text(t+'''
impl W {
    fn call(self,op:u32,b:W,index:u64)->Option<[u64;3]>{
        let mut dst=[0;3];
        let src=[self.x,self.y,self.z,b.x,b.y,b.z].map(f64::to_bits);
        port_ffi::co_wide(op,&src,index,&mut dst).unwrap().then_some(dst)
    }
}
''')
p=src/'near.rs'
p.write_text(p.read_text().replace('use crate::wide::{clamp, Few, W};','use crate::wide::W;'))
p=src/'near.rs'
t=body(p.read_text(),'fn eq(','port_ffi::co_facet_equal(3,3).unwrap()')
t=body(t,'fn fmt(','''let mut name=[0;5];
let n=port_ffi::co_facet_name(&mut name).unwrap();
f.write_str(std::str::from_utf8(&name[..n as usize]).unwrap())''')
p.write_text(t)
p=src/'pair.rs'
p.write_text(body(p.read_text(),'fn seeds(','port_ffi::co_pair_seeds(a.seeds(),b.seeds()).unwrap()'))
p=src/'contact.rs'
t=body(p.read_text(),'fn encode(','''let mut buf=[0;20];
let n=port_ffi::co_contact_header(self.0.len() as u64,&mut buf).unwrap();
assert_eq!(n,4,"a length fits in 32 bits");
w.raw(&buf[..4]);
for row in &self.0 {
    let n=port_ffi::co_contact_bytes(contact_key(row.low),contact_key(row.high),row.phase as u32,&mut buf).unwrap();
    assert_eq!(n,20);
    w.raw(&buf);
}''')
p.write_text(t)
p=src/'placed.rs'
t=p.read_text()
t=t[:t.index("/// A quaternion's rotation")]+t[t.index('impl Placed {'):]
t=t[:t.index('/// The smallest power')]+t[t.index('pub(crate) fn extent('):t.index('/// The bounds of a shape whose seeded')]
t=body(t,'fn fmt(','''let (tag,a,b)=match self {
    Unplaced::Size(v)=>(1,format!("{v:?}"),String::new()),
    Unplaced::Pose(v)=>(2,format!("{v:?}"),String::new()),
    Unplaced::Offset(v)=>(3,format!("{v:?}"),String::new()),
    Unplaced::Stretched{shape,scale}=>(4,format!("{shape:?}"),format!("{scale:?}"))
};
let mut dst=vec![0;a.len()+b.len()+160];
let n=port_ffi::co_unplaced(tag,a.as_bytes(),b.as_bytes(),&mut dst).unwrap();
f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())''')
p.write_text(t)
p=src/'source.rs'
t=p.read_text()
a=t.index('assert!(port_ffi::co_cells(')
b=t.index('\n}\n}',a)
t=t[:a]+'''for ordinal in 0.. {
    let r=port_ffi::co_cell_request(x,z,ordinal).unwrap();
    match r.code{0=>break,1=>each([r.x,r.z]),_=>panic!("a test past 65536 cells: shorten it")}
}'''+t[b+2:]
t=t.replace('let a=[o.x,o.z,self.spacing,h([i,j]),h([i+1,j]),h([i+1,j+1]),h([i,j+1])].map(f32::to_bits);','''let mut a=[o.x.to_bits(),o.z.to_bits(),self.spacing.to_bits(),0,0,0,0];
for corner in 0.. {
    let r=port_ffi::co_height_request(i,j,corner).unwrap();
    if r.code==0{break}
    a[3+corner as usize]=h([r.x,r.z]).to_bits();
}''')
a=t.index('        let version = match')
b=t.index('        let kept = seen',a)
t=t[:a]+'''        let version=port_ffi::co_version(self.version,self.seeds).unwrap();
        let key=port_ffi::CoGridRow{x:bits[0],y:bits[1],z:bits[2],spacing:bits[3],
            left:self.min[0] as u32,low:self.min[1] as u32,right:self.max[0] as u32,high:self.max[1] as u32,version};
'''+t[b:]
t=t.replace('key: ([u32; 4], [i32; 4], u64),','key: port_ffi::CoGridRow,').replace('read: Vec<u64>,','read: Vec<port_ffi::CoAuditRow>,')
t=t.replace('''if let Err(at) = out.binary_search(&o) {
                        out.insert(at, o);
                    }''','''let pack=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
                    let key=pack(owner);
                    let mut s=port_ffi::co_overlap_step(0,out.len() as u64,key,0,false).unwrap();
                    while s.code==0 {
                        s=port_ffi::co_overlap_step(s.lo,s.hi,key,pack(out[s.at as usize].entity),true).unwrap();
                    }
                    if s.code==1 {out.insert(s.at as usize,o);}''')
a=t.index('            if let Some(origin) = ray')
b=t.index('            hit(h);',a)
t=t[:a]+'''            match port_ffi::co_source_hit(ray.is_some(),t.distance.to_bits(),t.depth.to_bits()).unwrap(){
                1=>h.depth=0.,
                2=>{h.depth=0.;h.point=ray.unwrap();h.normal=Vec3::ZERO;},
                _=>{}
            }
'''+t[b:]
p.write_text(t)
p=src/'world.rs'
t=p.read_text().replace('    dirs: Vec<W>,','''    pub(crate) indices: Vec<u32>,
    dirs: Vec<W>,''')
p.write_text(t)
p=src/'lib.rs'
t=p.read_text()
a=t.index('    let (every, kept, strays)')
b=t.index('    match since.filter',a)
t=t[:a]+'''    let columns=port_ffi::co_columns(plan,seeds,plan==1 && spatial::offsets(w)).unwrap();
'''+t[b:]
t=t.replace('if !has(seeds, Seed::DerivedOutsideSaved) {','if columns&1!=0 {',1).replace('if strays {','if columns&2!=0 {').replace('if !kept {','if columns&4!=0 {').replace('if spatial::offsets(w) && !has(seeds, Seed::OffsetUnread) {','if columns&8!=0 {')
t=t.replace('if let Some(e) = owners.get(i as usize).copied().flatten() { read.push(e); }',
    'if let Ok(g)=u32::try_from(port_ffi::co_marked(&owners,i).unwrap()) { read.push(((i as u64)<<32)|g as u64); }')
t=t.replace('read.push(e)', 'read.push(((e.index as u64)<<32)|e.generation as u64)')
a=t.index('    shared_sort_by_with(&mut read')
b=t.index('        work.bump',a)
t=t[:a]+'''    let mut lease=scratch.borrow_mut();
    let s=&mut *lease;
    s.indices.resize(read.len(),0);
    let n=port_ffi::co_dirty(&read,&mut s.indices).unwrap() as usize;
    for &i in &s.indices[..n] {
        let k=read[i as usize];
        let e=Entity{index:(k>>32) as u32,generation:k as u32};
'''+t[b:]
t=t.replace('    (me.read, me.owners) = (read, owners);','    drop(lease);\n    (me.read, me.owners) = (read, owners);')
t=t.replace('_seeds & (1 << _seed as u32) != 0','port_ffi::co_seed(_seeds,_seed as u32,false).unwrap()!=0')
t=t.replace('b | 1 << *s as u32','port_ffi::co_seed(b,*s as u32,true).unwrap()')
t=t.replace('w.capability_mut::<Collide>().seeds |= 1 << seed as u32;','let c=w.capability_mut::<Collide>(); c.seeds=port_ffi::co_seed(c.seeds,seed as u32,true).unwrap();')
p.write_text(t)
p=src/'world.rs'
t=p.read_text().replace('pub(crate) sort: SortScratch,','ordered: Vec<port_ffi::CoHitRow>,')
t=body(t,'fn spatial(','''let spec=port_ffi::co_spatial(self.layers,self.unlayered,seeds).unwrap();
let f=match spec{0x100000000=>spatial::Filter::ALL,_=>spatial::Filter::layers(spec as u32)};
self.except.map_or(f,|e|f.except(e))''')
t=t.replace('if has(self.seeds(), Seed::FreshLists) {','let flags=port_ffi::co_prepare(n as u64,found.len() as u64,self.seeds()).unwrap();\n        if flags&1!=0 {').replace('if found.len() < n {','if flags&2!=0 {').replace('if has(self.seeds(), Seed::QueryScansAll) {','if flags&4!=0 {')
t=body(t,'fn sort_hits(',Path('oracle/adapter/hits.rs').read_text())
t=body(t,'fn boxed(','''let mut dst=[0;6];
assert!(port_ffi::co_box_query(&[lo.x,lo.y,lo.z,hi.x,hi.y,hi.z].map(f64::to_bits),&mut dst).unwrap());
let [a,b,c,d,e,f]=dst.map(f32::from_bits);
InBox{min:Vec3::new(a,b,c),max:Vec3::new(d,e,f),filter:filter.spatial(self.seeds())}''')
p.write_text(t)

# Keep the typed debug cell in Rust. K updates its six counters in place.
p=src/'lib.rs'
t=p.read_text()
a=t.index('    pub(crate) fn bump(')
b=t.index('\n}',a)
t=t[:a]+'''    pub(crate) fn bump(&self, _field:u32, _delta:u64) {
        #[cfg(debug_assertions)] {
            let w=self.0.get();
            let mut values=[w.rows,w.extents,w.layers,w.candidates,w.tested,w.exhausted];
            assert!(port_ffi::co_work(&mut values,_field,_delta).unwrap(),"attempt to add with overflow");
            let [rows,extents,layers,candidates,tested,exhausted]=values;
            self.0.set(Work{rows,extents,layers,candidates,tested,exhausted});
        }
    }'''+t[b:]
for slot,field in enumerate(['rows','extents','layers']):
    t=re.sub(r'work\.bump\(\|c\|\s*c\.'+field+r'\s*\+=\s*1\)',f'work.bump({slot},1)',t)
assert 'bump(|' not in t
p.write_text(t)
p=src/'world.rs'
t=p.read_text().replace('self.work.bump(|c| c.tested += ','self.work.bump(4,').replace('self.work.bump(|c| c.exhausted += ','self.work.bump(5,')
a=t.index('        self.work.bump(|c| {')
b=t.index('        });',a)+len('        });')
t=t[:a]+'''        #[cfg(debug_assertions)]
        for list in &found[..n] { self.work.bump(3,list.len() as u64); }'''+t[b:]
assert 'bump(|' not in t
p.write_text(t)
