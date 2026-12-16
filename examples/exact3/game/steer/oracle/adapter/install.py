dependent='exact-game-lantern-field'
p=src/'lib.rs'
t=p.read_text()
start=t.index('        motion::check_ge0("max_speed"')
t=t[:start]+'''        let cfg=port_ffi::st_rates(max_speed.to_bits(),turn_rate.to_bits(),hz).unwrap();
        match cfg.code {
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
p=src/'behaviours.rs'
t=p.read_text()
t=body(t,'pub fn blend_weighted(','''check_pose("from",from);
combine(from,steers.iter().copied(),lim,false)''')
t=body(t,'pub fn blend_priority(','''check_pose("from",from);
check_ge0("thresh",thresh);
if steers.is_empty(){refusal::priority_empty()}
combine(from,steers.iter().copied().map(|s|(s,thresh)),lim,true)''')
t=t[:t.index('    let (pl, mut cur, wp64)')]+'''    let t=from.translation;
    let mut cur=idx;
    loop {
        let e=path[cur];
        let a=[t.x,t.y,t.z,e.x,e.y,e.z].map(f32::to_bits);
        match port_ffi::st_follow(&a,plane_id(lim),wp_r.to_bits(),cur+1==n,is_fault!(lim,FollowStuck)).unwrap(){
            0=>break,
            1=>cur+=1,
            _=>refusal::follow_waypoint(cur,e.x,e.y,e.z)
        }
    }
'''+t[t.index('    let r = if cur + 1 == n'):]
p.write_text(t+Path('oracle/adapter/blend.rs').read_text())
p=src/'motion.rs'
t=body(p.read_text(),'pub(crate) fn is_finite_v(','port_ffi::st_vector(v.x.to_bits(),v.y.to_bits(),v.z.to_bits()).unwrap()==0')
t=body(t,'pub(crate) fn is_unit_q(','port_ffi::st_rotation(q.x.to_bits(),q.y.to_bits(),q.z.to_bits(),q.w.to_bits()).unwrap()==0')
p.write_text(t.replace('if !(x.is_finite() && x >= 0.0)','if port_ffi::st_scalar(x.to_bits()).unwrap()!=0'))
p=src/'behaviours.rs'
t=p.read_text().replace('if !(slow_radius == 0.0 || slow_radius > reached)','if port_ffi::st_radial(slow_radius.to_bits(),reached.to_bits()).unwrap()!=0')
a=t.index('    if path.is_empty()')
b=t.index('    let t=from.translation;',a)
p.write_text(t[:a]+'''    let n=path.len();
    match port_ffi::st_cursor(n as u64,idx as u64).unwrap(){
        346=>refusal::follow_empty(),347=>refusal::follow_idx(idx,n),_=>{}
    }
'''+t[b:])
p=src/'school.rs'
t=p.read_text()
t=t[:t.index('use crate::motion::')]+'''use crate::motion::{check_ge0,check_pose,forward_of,motion};
'''+t[t.index('use crate::{is_fault, Plane, Steer};'):]
t=t.replace('    sort: SortScratch,','    keys:Vec<u64>,\n    order:Vec<u32>,\n    selected:Vec<Near>,')
t=t[:t.index('fn order_near(')]+t[t.index('/// Rules for'): ]
t=t[:t.index('fn coincident_dir(')]+t[t.index('fn steer_one('):]
t=t.replace('    use crate::motion::{w_dot, wide};','').replace('let fw = wide(from.translation);','let fw = from.translation;')
t=t.replace('let d = w_sub(wide(op.translation), fw);\n                let d2 = w_dot(d, d);','''let v=op.translation;
                let d2=f64::from_bits(port_ffi::st_distance(&[v.x,v.y,v.z,fw.x,fw.y,fw.z].map(f32::to_bits)).unwrap());''')
t=t.replace('if ml != ol {','if port_ffi::st_school_check(ml as u64,ol as u64).unwrap()!=0 {')
a=t.index('        let mut keep = 0;')
b=t.index('        if cfg!(debug_assertions)',a)
t=t[:a]+'''        let key=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
        scratch.keys.clear();
        scratch.keys.extend(found.iter().map(|v|key(v.entity)));
        scratch.order.resize(found.len(),0);
        let n=port_ffi::st_selection(key(e),r.max_neighbours as u64,idx_order,&mut scratch.keys,&mut scratch.order).unwrap() as usize;
        scratch.selected.clear();
        scratch.selected.extend(scratch.order[..n].iter().map(|&j|found[j as usize]));
        found.clear();
        found.extend_from_slice(&scratch.selected);
'''+t[b:]
p.write_text(t)
# Keep only transport, const declarations and validation dispatch in motion.
p=src/'motion.rs'
t=p.read_text()
def item(t,signature):
    a=t.index(signature)
    i=t.index('{',a)+1
    depth=1
    while depth:
        depth+=(t[i]=='{')-(t[i]=='}')
        i+=1
    return t[a:i]+'\n'
p.write_text(t[:t.index('/// Vector widened')]+t[t.index('pub(crate) fn is_finite_v'):t.index('pub(crate) fn turns_from')]+item(t,'pub(crate) fn forward_of(')+item(t,'pub(crate) fn motion('))
p=src/'behaviours.rs'
t=p.read_text()
t=t[:t.index('use crate::motion::')]+'''use crate::motion::{check_ge0,check_pose,check_v,is_finite_v,is_unit_q};
'''+t[t.index('use crate::refusal;'):]
for sig in ['fn clamp_lead_finite(','fn unit_roll(','fn check_wp(']:
    t=t.replace(item(t,sig),'')
p.write_text(t)

p=src/'refusal.rs'
t=p.read_text().replace('raise($code, vec![$($arg.into()),*]);','{let args=vec![$($arg.into()),*];raise(diagnostic(stringify!($name),args.len()),args);}')
t=t.replace('Fragment::new(format!($message), $code, vec![$($arg.into()),*])','{let text=format!($message);let args=vec![$($arg.into()),*];Fragment::new(text,diagnostic(stringify!($name),args.len()),args)}')
t=t.replace('Fragment::delivery($code, vec![$($arg.into()),*])','{let args=vec![$($arg.into()),*];Fragment::delivery(diagnostic(stringify!($name),args.len()),args)}')
t=t.replace('panic!($message);','panic!("{}",render(stringify!($name),&[$((&$arg,&$arg)),*]));')
t=t.replace('let text=format!($message);','let text=render(stringify!($name),&[$((&$arg,&$arg)),*]);')
p.write_text(t+Path('oracle/adapter/diagnostic.rs').read_text())
p=src/'motion.rs'
t=body(p.read_text(),'pub(crate) fn check_pose(','''let t=p.translation;
let q=p.rotation;
match port_ffi::st_pose(&[t.x,t.y,t.z,q.x,q.y,q.z,q.w].map(f32::to_bits)).unwrap(){
    0=>{},343=>crate::refusal::non_finite_translation(name,t.x,t.y,t.z),
    344=>crate::refusal::bad_rot(name,q),_=>unreachable!()
}''')
p.write_text(t)
p=src/'behaviours.rs'
t=p.read_text()
for name,op,args in [('seek',0,'target,Vec3::ZERO,reached,0.,0'),('arrive',6,'target,Vec3::ZERO,reached,slow_radius,0'),('pursue',1,'to,vel,stop,0.,lead_t'),('evade',2,'threat,vel,r,0.,lead_t'),('flee',7,'threat,Vec3::ZERO,radius,0.,0'),('avoid',4,'obs,Vec3::ZERO,radius,0.,horizon')]:
    kernel={6:0,7:2}.get(op,op)
    t=body(t,'pub fn '+name+'(',f'validate({op},from,{args.rsplit(",",1)[0]},0,0);direct({kernel},from,{args},lim,0,0)')
t=body(t,'pub fn wander(','''validate(3,from,Vec3::ZERO,Vec3::ZERO,0.,0.,0,0);
let mut words=[0;2];
for done in 0.. {
    let i=port_ffi::st_random_request(done).unwrap();
    if i==u32::MAX{break}
    words[i as usize]=roll(i);
}
direct(3,from,Vec3::ZERO,Vec3::ZERO,0.,0.,0,lim,words[0],words[1])''')
t=body(t,'pub fn follow(','''validate(8,from,Vec3::ZERO,Vec3::ZERO,stop,wp_r,path.len(),idx);
let t=from.translation;
let mut cur=idx;
loop {
    let e=path[cur];
    let a=[t.x,t.y,t.z,e.x,e.y,e.z].map(f32::to_bits);
    let r=port_ffi::st_waypoint(&a,plane_id(lim),wp_r.to_bits(),stop.to_bits(),path.len() as u64,cur as u64,is_fault!(lim,FollowStuck)).unwrap();
    match r.code{
        1=>cur=r.index as usize,
        0=>return (direct(0,from,e,Vec3::ZERO,f32::from_bits(r.stop),0.,0,lim,0,0),cur),
        _=>refusal::follow_waypoint(cur,e.x,e.y,e.z)
    }
}''')
t=body(t,'pub fn blend_weighted(','''validate(9,from,Vec3::ZERO,Vec3::ZERO,0.,0.,steers.len(),0);
combine(from,steers.iter().copied(),lim,false)''')
t=body(t,'pub fn blend_priority(','''validate(10,from,Vec3::ZERO,Vec3::ZERO,thresh,0.,steers.len(),0);
combine(from,steers.iter().copied().map(|s|(s,thresh)),lim,true)''')
for sig in ['fn check_cand(','fn seek_impl(','fn wander_impl(']:
    t=t.replace(item(t,sig),'')
p.write_text(t+Path('oracle/adapter/arguments.rs').read_text())
# Keep tests/common/script.rs untouched. Only the example's private copy
# lends game inputs to K for the hash and uses the requested simulation.
examples=game/'steer/examples'
fixture=(game/'steer/tests/common/script.rs').read_text()
fixture=fixture.replace('use exact_game_core::data::Hasher;','type Hasher=Vec<u32>;')
fixture=body(fixture,'fn hash_steer(','''let (v,q)=(s.velocity,s.facing);
h.extend([v.x,v.y,v.z,q.x,q.y,q.z,q.w].map(f32::to_bits));''')
fixture=fixture.replace('h.raw(&prev.to_le_bytes());','').replace('h.finish()','port_ffi::st_digest_tick(prev,&h).unwrap()')
fixture=body(fixture,'pub fn digest_600(','''let demo=port_ffi::st_demo().unwrap();
let mut sim=Sim::new::<SteerDemo>((),demo.seed,Identity::default()).unwrap();
sim.step(u64::from(demo.ticks));
let digest=sim.world().resource::<SteerDigest>().0;
digest''')
(examples/'support').mkdir(exist_ok=True)
(examples/'support/script.rs').write_text(fixture)
for file in ['steer_digest.rs','steer_digest_wasm.rs']:
    (examples/file).write_text((root/'game/steer/examples'/file).read_text().replace('../tests/common/script.rs','support/script.rs'))
p=examples/'steer_digest.rs'
p.write_text(body(p.read_text(),'fn main(','''use std::io::Write;
let mut bytes=[0;19];
let n=port_ffi::st_print_digest(script::digest_600(),&mut bytes).unwrap();
std::io::stdout().write_all(&bytes[..n as usize]).unwrap();'''))
p=src/'school.rs'
t=p.read_text()
a=t.index('    if port_ffi::st_school_check')
b=t.index('    if ml == 0',a)
t=t[:a]+'''    #[cfg(debug_assertions)] let fault=r.limits.fault as u32;
    #[cfg(not(debug_assertions))] let fault=0;
    let values=[r.radius,r.separation_radius,r.separation,r.alignment,r.cohesion];
    let plan=port_ffi::st_school_plan(ml as u64,ol as u64,r.max_neighbours as u64,scratch.found.len() as u64,r.filter==Filter::ALL,fault,&values.map(f32::to_bits)).unwrap();
    match plan.code{
        0=>{},356=>crate::refusal::school_len(ol,ml),
        i=>{let j=i as usize-1;crate::refusal::negative_scalar(["rule.radius","rule.separation_radius","rule.separation","rule.alignment","rule.cohesion"][j],values[j]);}
    }
'''+t[b:]
a=t.index('    let ov =')
b=t.index('    scratch.requests.clear()',a)
t=t[:a]+'''    let excludes_self=plan.exclude!=0;
    let k=plan.k.min(usize::MAX as u64) as usize;
'''+t[b:]
a=t.index('    scratch\n        .found\n        .resize_with')
b=t.index('    let found_lists',a)
t=t[:a]+'''    scratch.found.resize_with(plan.lists as usize,Vec::new);
'''+t[b:]
for case,field in [('KeepSchoolProjection','keep'),('CheckAllSchoolPoses','check_all'),('ScanAllMovers','scan'),('FreshNeighbourLists','reset'),('IndexOrder','in_order')]:
    t=t.replace('is_fault!(r.limits, '+case+')','plan.'+field+'!=0')
t=t.replace('poses: Vec<Option<SchoolPose>>','poses: Vec<port_ffi::StPoseRow>')
t=body(t,'fn pose(&self,', 'read_pose(&self.poses,entity)')
a=t.index('            scratch.poses.resize(')
b=t.index('        });',a)
t=t[:a]+'''            scratch.poses.resize(scratch.poses.len().max(at+1),Default::default());
            let (v,q,s)=(pose.translation,pose.rotation,pose.scale);
            let words=[v.x,v.y,v.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits);
            let p=match plane{None=>0,Some(Plane::Xy)=>1,Some(Plane::Xz)=>2};
            clear_from=port_ffi::st_project_pose(&mut scratch.poses,clear_from as u32,entity.index,
                entity.generation,p,keep_projection,&words).unwrap() as usize;
'''+t[b:]
t=t.replace('scratch.poses[mover.index as usize]','read_pose(&scratch.poses,mover)')
a=t.index('scratch.poses[e.index as usize]')
b=t.index('.expect("a checked mover pose")',a)
t=t[:a]+'read_pose(&scratch.poses,e)'+t[b:]
a=t.index('            scratch\n                .poses')
b=t.index('                .map(|pose|',a)
t=t[:a]+'            read_pose(&scratch.poses,n.entity)\n'+t[b:]
t+=Path('oracle/adapter/pose.rs').read_text()
p.write_text(t)

# The private projection accessor has no const callers. Public const
# builders and the public const Plane::normal keep their original types.
p=src/'lib.rs'
t=p.read_text().replace('pub(crate) const fn effective_plane','pub(crate) fn effective_plane')
p.write_text(body(t,'fn effective_plane(','''
    let plane=match self.plane {None=>0,Some(Plane::Xy)=>1,Some(Plane::Xz)=>2};
    #[cfg(debug_assertions)] let fault=self.fault as u32;
    #[cfg(not(debug_assertions))] let fault=0;
    match port_ffi::st_limits(self.max_speed.to_bits(),self.turn_rate.to_bits(),self.hz,plane,fault).unwrap().effective {
        0=>None,1=>Some(Plane::Xy),2=>Some(Plane::Xz),_=>unreachable!()
    }'''))
p=src/'school.rs'
t=p.read_text().replace('use exact_game_core::data::{shared_sort_by_with, SortScratch};','')
t=body(t,'fn scan_all(',Path('oracle/adapter/scan.rs').read_text())
t=t.replace('let (mut returned, mut visits) = (0u64, 0u64);','let mut totals=[0u64;2];')
t=t.replace('''        if cfg!(debug_assertions) {
            returned += found.len() as u64;
        }''','''        let returned=found.len() as u64;''')
t=t.replace('visits += found.len() as u64;', '''assert!(port_ffi::st_work(&mut totals,returned,found.len() as u64).unwrap(),"attempt to add with overflow");''')
t=t.replace('    (returned, visits)\n}', '    (totals[0],totals[1])\n}')
assert 'visits +=' not in t and 'returned +=' not in t
p.write_text(t)

p=src/'lib.rs'
t=p.read_text()
a=t.index('#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Limits')
b=t.index('    #[cfg(debug_assertions)]',a)
t=t[:a]+"""#[derive(Clone, Copy, PartialEq)]
pub struct Limits {
    rates: port_ffi::StRates,
    plane: Option<Plane>,
"""+t[b:]
a=t.index('        Self {',t.index('let cfg=port_ffi::st_rates('))
b=t.index('            #[cfg(debug_assertions)]',a)
t=t[:a]+"""        Self {
            rates: cfg,
            plane: None,
"""+t[b:]
for field in ('max_speed','turn_rate','hz'):
    t=t.replace('self.'+field,'self.rates.'+field)
# Keep the original public Rust Debug field names and pretty-printing flags.
p.write_text(t+"""
impl std::fmt::Debug for Limits {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        let mut d=f.debug_struct("Limits");
        d.field("max_speed",&self.rates.max_speed).field("turn_rate",&self.rates.turn_rate)
            .field("plane",&self.plane).field("hz",&self.rates.hz);
        #[cfg(debug_assertions)]
        d.field("fault",&self.fault);
        d.finish()
    }
}
""")
