use crate::{commands::Gradient,k::*};
use std::sync::Arc;
use exact_gpu_painter::{Allowance,Exhausted,Shade};
use exact_canvas::geom::Matrix;
type Rgba=[f32;4];
#[derive(Clone,Copy)]
enum Kind{
    Linear{from:[f64;2],to:[f64;2]},
    Radial{from:[f64;3],to:[f64;3]},
    Conic{angle:f64,center:[f64;2]},
}
impl Kind{
    fn q(self,m:Matrix)->[u64;15]{
        let mut q=[0;15];
        match self{
            Self::Linear{from,to}=>{q[0]=30;q[1..3].copy_from_slice(&from.map(f64::to_bits));q[3..5].copy_from_slice(&to.map(f64::to_bits))}
            Self::Radial{from,to}=>{q[0]=31;q[1..4].copy_from_slice(&from.map(f64::to_bits));q[4..7].copy_from_slice(&to.map(f64::to_bits))}
            Self::Conic{angle,center}=>{q[0]=33;q[1]=angle.to_bits();q[2..4].copy_from_slice(&center.map(f64::to_bits))}
        }
        q[7..13].copy_from_slice(&m.operands().map(f64::to_bits));
        q
    }
    fn offset(self,m:Matrix,x:u32,y:u32)->Option<f64>{
        let t=f64::from_bits(cp_offset(&self.q(m),x,y).unwrap());
        t.is_finite().then_some(t)
    }
}
struct Definition{kind:Kind,stops:Vec<u64>,view:Option<Arc<[u64]>>}
impl Definition{
    fn new(kind:Kind)->Self{Self{kind,stops:vec![],view:None}}
    fn add(&mut self,t:f64,c:Rgba){
        let [a,b,c,d]=c.map(|v|v.to_bits() as u64);
        self.stops.extend([t.to_bits(),a|(b<<32),c|(d<<32)]);
        self.view=None;
    }
    fn paint(&mut self,m:Matrix,alpha:f32,_:&mut Allowance)->Result<Gradient,Exhausted>{
        let mut q=self.kind.q(m);
        q[13]=alpha.to_bits() as u64;
        let stops=self.view.get_or_insert_with(||{
            let mut tmp=vec![0;self.stops.len()];
            cp_sort(&mut self.stops,&mut tmp).unwrap();
            self.stops.as_slice().into()
        }).clone();
        Ok(Gradient{q,stops,layer:false})
    }
}
impl Gradient{
    fn color(&self,x:u32,y:u32)->Rgba{self.eval(x,y,false)}
}
fn dither(x:u32,y:u32)->f32{cp_dither(x,y).unwrap()}
fn unit_angle(x:f32,y:f32)->f32{cp_angle(x,y).unwrap()}
#[path="gradient_tests.rs"] mod tests;
