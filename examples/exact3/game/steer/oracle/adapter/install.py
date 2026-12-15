dependent='exact-game-lantern-field'
p=src/'lib.rs'
t=p.read_text()
start=t.index('        motion::check_ge0("max_speed"')
t=t[:start]+'''        match port_ffi::st_limits_new(max_speed.to_bits(),turn_rate.to_bits(),hz).unwrap() {
            0=>{},1=>refusal::negative_scalar("max_speed",max_speed),
            2=>refusal::negative_scalar("turn_rate",turn_rate),
            _=>refusal::hz_zero(hz)
        }
'''+t[t.index('        Self {',start):]
p.write_text(body(t,'pub fn dt(','f32::from_bits(port_ffi::st_limits_dt(self.hz).unwrap())'))
p=src/'behaviours.rs'
t=p.read_text()
for sig,anchor,call in [
    ('fn seek_impl','    let pl =','direct(0,from,to,Vec3::ZERO,reached,sr,0,lim,0,0)'),
    ('pub fn pursue','    let pl =','direct(1,from,to,vel,stop,0.,lead_t,lim,0,0)'),
    ('pub fn evade','    let pl =','direct(2,from,threat,vel,r,0.,lead_t,lim,0,0)'),
    ('pub fn avoid','    let pl =','direct(4,from,obs,Vec3::ZERO,radius,0.,horizon,lim,0,0)')]:
    start=t.index('{',t.index(sig))+1
    t=body(t,sig,t[start:t.index(anchor,start)]+'    '+call)
t=body(t,'fn wander_impl','direct(3,from,Vec3::ZERO,Vec3::ZERO,0.,0.,0,lim,r0,r1)')
p.write_text(t+Path('oracle/adapter/direct.rs').read_text())
p=src/'motion.rs'
p.write_text(body(p.read_text(),'pub(crate) fn motion(','crate::behaviours::direct(5,from,want_dir,Vec3::ZERO,speed,0.,0,lim,0,0)'))
p=src/'motion.rs'
t=body(p.read_text(),'pub(crate) fn forward_of(','''let p=match plane{None=>0,Some(Plane::Xy)=>1,Some(Plane::Xz)=>2};
let mut dst=[0;3];
assert!(port_ffi::st_forward(&[q.x,q.y,q.z,q.w].map(f32::to_bits),p,&mut dst).unwrap());
let [x,y,z]=dst.map(f32::from_bits);
Vec3::new(x,y,z)''')
p.write_text(t)
p=src/'school.rs'
t=body(p.read_text(),'fn steer_one(',Path('oracle/adapter/school.rs').read_text())
a=t.index('    let k = r\n')
b=t.index('    scratch.requests.clear()',a)
t=t[:a]+'''    let k=port_ffi::st_school_k(r.max_neighbours as u64,excludes_self).unwrap().min(usize::MAX as u64) as usize;
'''+t[b:]
p.write_text(t)
