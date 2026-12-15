use exact_scene::{Metrics,text::{AxisOffer,Measurement,ResolvedStyle,StyledPlatform,TextRun}};
use std::io::Write;
use std::fs::File;
use std::cell::RefCell;
fn word(f:&mut File,n:u32){f.write_all(&n.to_le_bytes()).unwrap()}
fn span(f:&mut File,s:&str){word(f,s.len() as u32);f.write_all(s.as_bytes()).unwrap()}

struct Observer<'a> {
    log:RefCell<&'a mut File>,
    answer:Metrics,
}
impl StyledPlatform for Observer<'_> {
    fn measure(&self,request:&Measurement<'_>)->Metrics {
        let f=&mut *self.log.borrow_mut();
        let (tag,value)=match request.width {
            AxisOffer::Definite(v)=>(0,v.to_bits()),
            AxisOffer::MinContent=>(1,0),
            AxisOffer::MaxContent=>(2,0),
        };
        word(f,tag);word(f,value);word(f,request.runs.len() as u32);
        for run in request.runs {
            word(f,run.style.font_size.to_bits());
            span(f,run.text);
        }
        self.answer
    }
}
fn main(){
    let mut f=File::create("measure.bin").unwrap();
    let mut seed=764u32;
    let mut bits=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let names=["","Hello","🌸","測試","a\0b","é\u{301}"];
    for n in 0..32 {
        let width=bits();
        let offer=match n%3 {0=>AxisOffer::Definite(f32::from_bits(width)),1=>AxisOffer::MinContent,_=>AxisOffer::MaxContent};
        word(&mut f,n%3);
        word(&mut f,width);
        word(&mut f,n%9);
        let mut runs=Vec::new();
        for _ in 0..n%9 {
            let style=bits();let s=names[bits() as usize%names.len()];
            span(&mut f,s);
            word(&mut f,style);
            runs.push(TextRun::new(s,ResolvedStyle{font_size:f32::from_bits(style)}));
        }
        let answer=[bits(),bits(),bits()];
        for v in answer {word(&mut f,v)}
        let obs=Observer{log:RefCell::new(&mut f),answer:Metrics::new(f32::from_bits(answer[0]),f32::from_bits(answer[1]),f32::from_bits(answer[2]))};
        let m=obs.measure(&Measurement{runs:&runs,width:offer});
        for v in [m.width,m.height,m.baseline]{word(&mut f,v.to_bits())}
    }
}
