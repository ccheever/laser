#![allow(unused_variables,dead_code)]
// The two loop bodies come from model_draw.rs. Only the typed device
// handles and the two downstream callbacks are replaced with recorders.
use std::{cell::RefCell,ops::Range};
mod local_shadows {pub const ATLAS_NAME:&str="atlas";}
enum SolidsFault {EmptyBatches,StandInKept,StoodUndrawn,PlaceholderUnderStandIn,DeclinedCasts}
struct Motion(RefCell<bool>);
impl Motion {
    fn animation(&self)->&RefCell<bool>{&self.0}
    fn motion(&self)->Option<&RefCell<bool>>{None}
}
trait Pick {fn sockets(&self)->bool;fn pick(&self,p:u32,_:u64)->u32;}
impl Pick for bool {fn sockets(&self)->bool{*self}fn pick(&self,p:u32,_:u64)->u32{p}}
struct Table {motion:Motion,flags:u32,missing:[u32;28],pipelines:[u32;20],at:[[usize;3];2],placeholder:Option<u32>}
impl Table {fn seeded(&self,f:SolidsFault)->bool{self.flags&(1<<f as u32)!=0}}
struct Held {first_index:u32,reversed:u32,count:u32,base_vertex:i32}
struct Drawn {solids:u32}
struct Config {shadows:Option<()>,drawn:Option<Drawn>,shapes:Vec<((),Held)>}
impl Config {
    fn batches(&self,(_,pass):(Role,&mut Pass),_:[usize;2],key:u64,_:impl Iterator<Item=(u64,usize)>)->u32 {
        pass.out.extend([4,0,0,0,0,(key>>32) as u32]);1
    }
}
#[derive(PartialEq,Clone,Copy)]
enum Role {Color,Depth}
struct Batch([u32;6]);
impl Batch {
    fn new(slot:u32,op:u32)->Self{Self([op,slot,0,0,0,0])}
    fn range(mut self,first:u32,count:u32)->Self{self.0[2]=first;self.0[3]=count;self}
    fn base_vertex(mut self,base:i32)->Self{self.0[4]=base as u32;self}
    fn keys(mut self,r:Range<u64>)->Self{assert_eq!(r.end-r.start,1<<32);self.0[5]=(r.start>>32) as u32;self}
}
struct Pass {out:Vec<u32>,atlas:bool}
impl Pass {
    fn draw(&mut self,b:Batch){self.out.extend(b.0)}
    fn name(&self)->&str{if self.atlas{"atlas"}else{"main"}}
}
#[derive(Clone,Copy)]
struct Part{indices:[u32;2],vertices:[u32;2]}
struct Entry{size:[u32;2],handle:u64}
struct Model {ready:bool,stands:Vec<((u64,usize),u32)>,kinds:Vec<usize>,parts:Vec<Part>,first:u32,geometry:Option<u32>,entry:Entry,drawn:[[u32;2];4]}
include!("draw_loops.rs");
fn main(){
    let mut out=vec![];
    for t in 0..96u32 {
        let start=out.len();
        let moving=t&1!=0;
        let ready=t&2!=0;
        let sockets=t&4!=0;
        let mode=t/8%6;
        let colour=mode<2;
        let sun=usize::from(mode==3 || mode==1);
        let lit=usize::from(mode==1);
        let atlas=mode==4;
        let shadows=sun==1 || mode==5;
        let flags=if t<48 {0} else {[1,2,4,8,16,31][(t as usize/8)%6]};
        let mut a=Table{motion:Motion(RefCell::new(sockets)),flags,missing:std::array::from_fn(|j|j as u32),pipelines:std::array::from_fn(|j|j as u32),placeholder:Some(2),at:[[0,4,8],[0,4,0]]};
        if shadows{a.at=[[0,4,16],[8,12,18]]}
        let solids=Config{shadows:shadows.then_some(()),drawn:Some(Drawn{solids:3}),shapes:(0..4).map(|j|((),Held{first_index:17+j,reversed:29+j,count:67+j,base_vertex:j as i32-5})).collect()};
        let m=Model{ready,stands:vec![((0,0),1),((13,1),1),((22,2),1),((27,3),2)],kinds:(0..6).collect(),
            parts:(0..6).map(|j|Part{indices:[3*j,3+j],vertices:[15+j,11]}).collect(),first:431,geometry:Some(1),
            entry:Entry{size:[400,500],handle:2},drawn:std::array::from_fn(|j|std::array::from_fn(|w|u32::from((t/8+2*j as u32+w as u32)%5!=1)))};
        let mut pass=Pass{out:vec![],atlas};
        let i=285;
        out.extend([ready as u32,colour as u32,sun as u32,lit as u32,moving as u32,atlas as u32,sockets as u32,shadows as u32,flags,i as u32,m.first,m.entry.size[1]]);
        out.extend(m.drawn.into_iter().flatten());
        out.extend(a.at.into_iter().flatten().map(|x|x as u32));
        for (j,p) in m.parts.iter().enumerate(){out.extend([j as u32,p.indices[0],p.indices[1],p.vertices[0]])}
        for &((class,shape),_) in &m.stands {let h=&solids.shapes[shape].1;out.extend([class as u32,shape as u32,h.first_index,h.reversed,h.count,h.base_vertex as u32])}
        let f=if moving {animated} else {rigid};
        let n=f(&a,&solids,&m,i,&mut pass,[sun,lit],if colour{Role::Color}else{Role::Depth});
        assert_eq!(n as usize*6,pass.out.len());
        out.push(n);
        out.extend(pass.out);
        assert!(out.len()<=start+387);
        out.resize(start+387,0);
    }
    std::fs::write("draw.bin",out.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()).unwrap();
}
