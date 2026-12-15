use super::*;
use std::cmp::Ordering;
use game_k::shape as k;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Big([u32;20]);
impl Big{
    pub const ZERO:Self=Self([0;20]);
    pub fn of(x:f32)->Self{
        let mut v=Self::ZERO;
        assert!(k::game_space_big_of(x,&mut v.0).unwrap(),"{x} is finite");
        v
    }
    fn calc(self,b:Self,op:u32,why:&str)->Self{
        let mut v=Self::ZERO;
        assert!(k::game_space_big_calc(&self.0,&b.0,op,&mut v.0).unwrap(),"{why}");
        v
    }
    pub fn add(self,b:Self)->Self{self.calc(b,0,"a sum fits")}
    pub fn sub(self,b:Self)->Self{self.calc(b,1,"a difference is at least zero")}
    pub fn mul(self,b:Self)->Self{self.calc(b,2,"a product fits")}
    pub fn square(self)->Self{self.mul(self)}
}
impl Ord for Big{
    fn cmp(&self,b:&Self)->Ordering{k::game_space_big_cmp(&self.0,&b.0).unwrap().cmp(&0)}
}
impl PartialOrd for Big{fn partial_cmp(&self,b:&Self)->Option<Ordering>{Some(self.cmp(b))}}
pub fn diff(a:f32,b:f32)->Big{
    let mut v=Big::ZERO;
    assert!(k::game_space_big_diff(a,b,&mut v.0).unwrap(),"{a} is at least {b}");
    v
}
fn xyz(v:Vec3)->k::SpacePoint3{k::SpacePoint3{x:v.x,y:v.y,z:v.z}}
pub fn near2(b:&Aabb,p:Vec3)->Big{
    let mut v=Big::ZERO;
    assert!(k::game_space_big_near(xyz(b.min),xyz(b.max),xyz(p),&mut v.0).unwrap());
    v
}
pub fn rounds(d:f32,square:Big)->bool{
    match k::game_space_big_rounds(d,&square.0).unwrap(){
        0=>false,1=>true,_=>panic!("a finite neighbour is required"),
    }
}
