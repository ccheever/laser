use crate::ffi::*;
use exact_game_math::{Vec3,Quat,Pose};
use std::ops::{Add,Div,Mul,Neg,Sub};

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Point(pub [f64;3]);
fn p(a:Point)->PcPoint{let [x,y,z]=a.0;PcPoint{x,y,z}}
fn point(a:PcPoint)->Point{Point([a.x,a.y,a.z])}
fn v(a:Vec3)->GMV3{GMV3{x:a.x,y:a.y,z:a.z}}
fn vec3(a:GMV3)->Vec3{Vec3::new(a.x,a.y,a.z)}
fn q(a:Quat)->GMQuat{GMQuat{x:a.x,y:a.y,z:a.z,w:a.w}}
fn quat(a:GMQuat)->Quat{Quat{x:a.x,y:a.y,z:a.z,w:a.w}}
fn pose(a:Pose)->GMPose{GMPose{t:v(a.translation),q:q(a.rotation),s:v(a.scale)}}
impl From<Vec3> for Point{
    fn from(a:Vec3)->Self{point(pc_point_from(v(a)).unwrap())}
}
impl Add for Point{
    type Output=Self;
    fn add(self,b:Self)->Self{point(pc_point_add(&p(self),&p(b)).unwrap())}
}
impl Sub for Point{
    type Output=Self;
    fn sub(self,b:Self)->Self{point(pc_point_sub(&p(self),&p(b)).unwrap())}
}
impl Neg for Point{
    type Output=Self;
    fn neg(self)->Self{point(pc_point_neg(&p(self)).unwrap())}
}
impl Mul<f64> for Point{
    type Output=Self;
    fn mul(self,k:f64)->Self{point(pc_point_mul(&p(self),k).unwrap())}
}
impl Div<f64> for Point{
    type Output=Self;
    fn div(self,k:f64)->Self{point(pc_point_div(&p(self),k).unwrap())}
}
impl Point{
    pub const ZERO:Self=Self([0.;3]);
    pub fn dot(self,b:Self)->f64{pc_point_dot(&p(self),&p(b)).unwrap()}
    pub fn cross(self,b:Self)->Self{point(pc_point_cross(&p(self),&p(b)).unwrap())}
    pub fn length_squared(self)->f64{pc_point_length_squared(&p(self)).unwrap()}
    pub fn length(self)->f64{pc_point_length(&p(self)).unwrap()}
    pub fn unit(self)->Self{point(pc_point_unit(&p(self)).unwrap())}
    pub fn to_vec(self)->Vec3{vec3(pc_point_to_vec(&p(self)).unwrap())}
}
pub fn turn(r:Quat,x:Point)->Point{point(pc_turn(q(r),&p(x)).unwrap())}
pub fn rotate_unit(r:Quat,x:Point)->Point{point(pc_rotate_unit(q(r),&p(x)).unwrap())}
pub fn advance_origin(start:Pose,end:Quat,centre:Vec3,speed:Vec3,h:f32)->Vec3{
    vec3(pc_advance_origin(&pose(start),q(end),v(centre),v(speed),h).unwrap())
}
pub fn from_segment(x:Vec3,[a,b]:[Vec3;2])->Vec3{vec3(pc_from_segment(v(x),v(a),v(b)).unwrap())}
pub fn lower(x:f64)->f32{pc_lower(x).unwrap()}
pub struct SupportAxis{pub direction:Point,pub offset:f64,pub length:f64}
impl SupportAxis{
    fn from_k(x:PcSupportAxis)->Self{Self{direction:point(x.direction),offset:x.offset,length:x.length}}
    pub fn new(a:Pose,o:Vec3,n:impl Into<Point>)->Self{
        Self::from_k(pc_support_axis_new(&pose(a),v(o),&p(n.into())).unwrap())
    }
    pub fn through(self,a:Pose)->Self{
        let x=PcSupportAxis{direction:p(self.direction),offset:self.offset,length:self.length};
        Self::from_k(pc_support_axis_through(&x,&pose(a)).unwrap())
    }
}
#[derive(Clone,Copy)]
pub struct Anchor{
    pub offset:Point,pub translating:bool,pub rotation:Quat,pub owner_rotation:Quat,
    pub at:f32,pub round:bool,pub normal:Point,pub gap:f64,pub depth:f32,
}
impl Anchor{
    pub fn new(a:Pose,b:Pose,at:f32,round:bool,translating:bool)->Self{
        let x=pc_anchor_new(&pose(a),&pose(b),at,round,translating).unwrap();
        Self{offset:point(x.offset),translating:x.translating,rotation:quat(x.rotation),
            owner_rotation:quat(x.owner_rotation),at:x.at,round:x.round,normal:point(x.normal),gap:x.gap,depth:x.depth}
    }
    fn k(self)->PcAnchor{
        PcAnchor{offset:p(self.offset),translating:self.translating,rotation:q(self.rotation),
            owner_rotation:q(self.owner_rotation),at:self.at,round:self.round,normal:p(self.normal),gap:self.gap,depth:self.depth}
    }
    pub fn principal(a:Point)->Point{point(pc_anchor_principal(&p(a)).unwrap())}
    pub fn position(self,a:Pose)->Vec3{vec3(pc_anchor_position(&self.k(),&pose(a)).unwrap())}
    pub fn orientation(self,a:Quat)->Quat{quat(pc_anchor_orientation(&self.k(),q(a)).unwrap())}
}
