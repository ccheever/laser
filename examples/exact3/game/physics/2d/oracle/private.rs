// Appended to a scratch copy, so the original private methods remain callable.
use exact_game_math::Quat;
trait Words {
    fn push_words(self, words:&mut Vec<u64>);
}
impl Words for f32 { fn push_words(self,w:&mut Vec<u64>){ w.push(self.to_bits().into()); } }
impl Words for f64 { fn push_words(self,w:&mut Vec<u64>){ w.push(self.to_bits()); } }
impl Words for u64 { fn push_words(self,w:&mut Vec<u64>){ w.push(self); } }
impl Words for u32 { fn push_words(self,w:&mut Vec<u64>){ w.push(self.into()); } }
impl Words for u8 { fn push_words(self,w:&mut Vec<u64>){ w.push(self.into()); } }
impl Words for u16 { fn push_words(self,w:&mut Vec<u64>){ w.push(self.into()); } }
impl Words for bool { fn push_words(self,w:&mut Vec<u64>){ w.push(self.into()); } }
impl Words for V { fn push_words(self,w:&mut Vec<u64>){ self.x.push_words(w); self.y.push_words(w); } }
impl Words for Vec3 { fn push_words(self,w:&mut Vec<u64>){ xy(self).push_words(w); self.z.push_words(w); } }
impl Words for Quat { fn push_words(self,w:&mut Vec<u64>){
    for a in [self.x,self.y,self.z,self.w] {a.push_words(w);}
} }
impl Words for Pose { fn push_words(self,w:&mut Vec<u64>){
    self.translation.push_words(w);self.rotation.push_words(w);self.scale.push_words(w);
} }
impl Words for Body { fn push_words(self,w:&mut Vec<u64>){
    self.origin().push_words(w);self.pose.rotation.push_words(w);
    self.p.push_words(w);self.rot.push_words(w);self.v.push_words(w);self.spin.push_words(w);
} }
macro_rules! words {($($x:expr),*)=>{{let mut list=Vec::new(); $(($x).push_words(&mut list);)* list}}}
macro_rules! case {($name:literal,[$($x:expr),*],[$($y:expr),*])=>{
    println!(r#"["{}",{:?},{:?}]"#,$name,words!($($x),*),words!($($y),*));
}}
fn main() {
    // Check the target descriptor independently of the K implementation.
    let x=std::hint::black_box(-0.0f32);
    let y=std::hint::black_box(0.0f32);
    let ieee=cfg!(target_arch="aarch64");
    assert_eq!(x.min(y).to_bits(), if ieee {x.to_bits()}else{y.to_bits()});
    assert_eq!(y.min(x).to_bits(), x.to_bits());
    println!("@minimum {} {}", std::env::consts::ARCH, ieee);
    let p=V::new;
    for (i,spin) in include!(concat!(env!("S"),"/spins.rs")).into_iter().chain([0.,-0.,1e-8,400.]).enumerate() {
        let mut b=Body::default();
        b.rigid.motion_kind=[2,1,2,0][i%4];
        b.rigid.ccd_mode=(i%2) as u8;
        b.rigid.linear_damping=0.05;
        b.rigid.angular_damping=0.09;
        b.rigid.gravity_scale=1.5;
        b.mass.local_centre=[-0.2,0.35];
        b.mass.inv_mass=0.5;
        b.mass.inv_inertia=if i%3==0 {0.} else {1.5};
        b.saved.angular=spin;
        b.saved.linear=[2.,-0.25];
        b.saved.flags=(i%2) as u16;
        b.pose=Pose{translation:Vec3::new(8.,-9.,0.),rotation:Quat::from_axis_angle(Vec3::Z,spin*0.5),..Pose::IDENTITY};
        b.force.force=[0.,-1.];
        b.force.torque=0.25;
        let centre=vec2(b.mass.local_centre);
        let r=b.rigid;
        b.sync();
        case!("sync",[b.origin(),b.pose.rotation,centre,vec2(b.saved.linear),spin,b.dynamic(),b.mass.inv_inertia>0.],[b]);
        case!("basis",[b.pose.rotation],[basis(b.pose.rotation)]);
        case!("canonical",[b.pose.rotation],[canonical_quat(b.pose.rotation).unwrap()]);
        if i%3==1 {b.target=Some(Pose::IDENTITY);b.prescribed_linear=p(1.,-2.);}
        if i%2==1 { b.force=Forces2D::default(); }
        case!("awake",[r.motion_kind,b.saved.flags,vec2(b.force.force),b.force.torque,b.target.is_some()],[b.awake()]);
        case!("moving",[b.target.is_some(),b.prescribed_linear,b.spin],[b.moving_prescription()]);
        let (v,radius)=b.sweep_motion(2.);
        case!("sweep_motion",[b.target.is_some(),b.prescribed_linear,b.v,centre,2f32],[v,radius]);
        let h=1./60.;
        let g=p(1.,-10.);
        let old=b;
        b.accelerate(g,h);
        case!("accelerate",[r.motion_kind,old.v,old.spin,g,r.gravity_scale,vec2(b.force.force),b.force.torque,b.mass.inv_mass,b.mass.inv_inertia,r.linear_damping,r.angular_damping,h],[b.v,b.spin]);
        let old=b;
        b.drift(h).unwrap();
        case!("drift",[old,centre,b.target.is_some(),b.prescribed_linear,r.ccd_mode==1,h],[b]);
        case!("rotate",[b.rot,b.p],[rotate(b.rot,b.p)]);
        case!("unrotate",[b.rot,b.p],[unrotate(b.rot,b.p)]);
        case!("cross",[b.rot,b.p],[cross(b.rot,b.p)]);
    }
    for i in 0..9 {
        let mut t=Pose::IDENTITY;
        match i {
            1=>t.translation.z=f32::NAN,2=>t.rotation.w=f32::INFINITY,3=>t.scale.x=f32::NAN,
            4=>t.scale.y=0.5,5=>t.rotation.x=0.001,6=>t.rotation.y=0.01,
            7=>t.rotation.w=1.00011,8=>t.rotation.w=1.00009,_=>{}
        }
        let code=match planar(t){
            Ok(_)=>0u32,Err(StepError::Invalid("nonfinite scalar"))=>1,
            Err(StepError::Invalid("quaternion"))=>2,Err(StepError::Invalid("rigid pose"))=>3,
            other=>panic!("{other:?}"),
        };
        case!("planar",[t],[code]);
    }
}
