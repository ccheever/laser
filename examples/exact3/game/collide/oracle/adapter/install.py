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
