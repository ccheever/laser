use crate::ffi;
use core::ops::{Add,Div,Mul,Neg,Sub};
pub const L:usize=4;
#[derive(Clone,Copy,Debug,Default)]
pub struct F(pub [f32;L]);
pub type M=[u32;L];
pub const ZERO:F=F([0.;L]);
pub const ONE:F=F([1.;L]);
fn pack(op:u32,a:M,b:M,m:M)->M{
    let mut r=[0;4];
    let mut x=[0;12];
    x[..4].copy_from_slice(&a);
    x[4..8].copy_from_slice(&b);
    x[8..].copy_from_slice(&m);
    assert_eq!(ffi::pc_lanes(op,&x,&mut r).unwrap(),0);
    r
}
fn apply(op:u32,a:F,b:F,m:M)->F{
    F(pack(op,a.bits(),b.bits(),m).map(f32::from_bits))
}
fn gather(f:impl Fn(usize)->u32)->M{
    let mut words=[0;L];
    let mut done=0;
    loop{
        let i=ffi::pc_lane_request(done).unwrap();
        if i==u32::MAX{return words;}
        words[i as usize]=f(i as usize);
        done+=1;
    }
}
pub fn each(f:impl Fn(usize)->f32)->F{
    F(pack(48,gather(|i|f(i).to_bits()),[0;4],[0;4]).map(f32::from_bits))
}
pub fn mask(f:impl Fn(usize)->bool)->M{
    pack(47,gather(|k|u32::from(f(k))),[0;4],[0;4])
}
pub fn and(a:M,b:M)->M{pack(40,a,b,[0;4])}
pub fn or(a:M,b:M)->M{pack(41,a,b,[0;4])}
pub fn not(a:M)->M{pack(42,a,[0;4],[0;4])}
pub fn select(m:M,a:F,b:F)->F{apply(43,a,b,m)}
pub fn up(a:F,b:F)->F{apply(44,a,b,[0;4])}
pub fn low(a:F,b:F)->F{apply(45,a,b,[0;4])}
pub fn below(a:f32,b:f32)->bool{pack(51,[a.to_bits(),b.to_bits(),0,0],[0;4],[0;4])[0]!=0}
macro_rules! op {
    ($t:ident,$f:ident,$n:literal)=>{impl $t for F{
        type Output=F;
        fn $f(self,b:F)->F{apply($n,self,b,[0;4])}
    }};
}
op!(Add,add,30);
op!(Sub,sub,31);
op!(Mul,mul,32);
op!(Div,div,33);
impl Neg for F{
    type Output=F;
    fn neg(self)->F{apply(34,self,ZERO,[0;4])}
}
impl F{
    fn bits(self)->M{self.0.map(f32::to_bits)}
    pub fn gt(self,b:F)->M{pack(35,self.bits(),b.bits(),[0;4])}
    pub fn ge(self,b:F)->M{pack(36,self.bits(),b.bits(),[0;4])}
    pub fn le(self,b:F)->M{pack(37,self.bits(),b.bits(),[0;4])}
    pub fn lt(self,b:F)->M{pack(38,self.bits(),b.bits(),[0;4])}
    pub fn eq(self,b:F)->M{pack(39,self.bits(),b.bits(),[0;4])}
    pub fn splat(x:f32)->F{apply(49,F([x,0.,0.,0.]),ZERO,[0;4])}
    pub fn div_on(self,m:M,d:F)->F{apply(46,self,d,m)}
    pub fn contact_bias(self,cap:F,held:F,mass:F,decay:F,speed:F,(rest,swept):(F,M))->F{
        let mut x=[0;32];
        for (dst,src) in x.chunks_exact_mut(4).zip([self.bits(),cap.bits(),held.bits(),mass.bits(),decay.bits(),speed.bits(),rest.bits(),swept]){
            dst.copy_from_slice(&src);
        }
        let mut y=[0;4];
        assert_eq!(ffi::pc_lanes(50,&x,&mut y).unwrap(),0);
        F(y.map(f32::from_bits))
    }
}
#[cfg(test)]
#[path = "../tests/unit/lanes.rs"]
mod tests;
