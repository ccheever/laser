// Use the whole pinned encoder with scalar handles and a command log.
// The fixture supplies two pipelines and one mesh with optional indices.
use std::cell::Cell;
use super::Span;
type Rect=u16;
const PRODUCER_GROUP:u32=1;
const INPUT_GROUP:u32=2;
enum Command {
    SetScissor(Rect), SetBindGroup(u32,u32), SetPipeline(u32),
    SetVertexBuffer(u32,u32,u64,u64), SetIndexBuffer(u32,u32,u64,u64),
    Draw(Span,Span), DrawIndexed(Span,i32,Span),
}
#[derive(Default)]
struct Writer {commands:Vec<Command>}
impl Writer {fn push(&mut self, c:Command){self.commands.push(c)}}
struct MadePipeline {handle:u32,inputs:Option<()>}
struct Extra {pick:fn(&Extra,u32)->u32,calls:Cell<u32>}
struct Made {
    groups:Option<([u32;2],u32)>,
    pipelines:Vec<MadePipeline>,
    extra:Option<Extra>,
    geometry:Vec<((u32,u64),Option<(u32,u32,u64)>)>,
}
impl Made {
    fn input(&self,_:u32,_:u32,#[cfg(debug_assertions)] _: &Cell<u64>)->Option<(&u32,())>{Some((&15,()))}
}
mod zero_base {
    pub(super) struct ZeroBase(pub bool);
    impl ZeroBase {pub fn find(&self,_:usize,_:u32,_:u32)->Option<u32>{self.0.then_some(19)}}
}
struct Tables{tables:Vec<Option<Vec<MadePipeline>>>}
struct Gpu {
    made:Vec<Made>,zero_base:zero_base::ZeroBase, sampling_bind_comparisons:Cell<u64>,
    tables:Tables,
}
impl Gpu {fn variant(&self,_:usize)->Option<&Tables>{Some(&self.tables)}}
include!(concat!(env!("OUT_DIR"),"/emission_body.rs"));

pub fn trace<const FIXED:bool>(i:u32)->Vec<u32> {
    let on=|flag| i&flag!=0;
    let pipes=|base| vec![MadePipeline{handle:base,inputs:Some(())},
                           MadePipeline{handle:base+1,inputs:None}];
    let made=Made {
        groups:Some(([10,11],12)),pipelines:pipes(20),
        extra:on(2).then(||Extra{calls:Cell::new(0),pick:|e,v|{e.calls.set(e.calls.get()+1);v}}),
        geometry:vec![((16,32),on(4).then_some((17,1,8)))],
    };
    let gpu=Gpu{made:vec![made],zero_base:zero_base::ZeroBase(on(8)),
        sampling_bind_comparisons:Cell::new(0),
        tables:Tables{tables:vec![on(16).then(||pipes(30))]}};
    let mut sink=Writer::default();
    let mut emit=gpu.emit(&mut sink,13,0,(i%2) as usize,on(32).then_some(0));
    let calls=Cell::new(0);
    let mut current=2;
    let clips:[u16;6]=[1,1,3,0,0,2];
    let spans=[(4,7),(5,9),(0,1),(0,2),(7,11),(0,3)];
    let n=if on(64){6}else{4};
    let draws=emit.batch_clipped::<FIXED>(0,0,on(4),(5,4,-2),&spans,&clips[..n],|c|{
        calls.set(calls.get()+1);
        (c!=3).then_some(c)
    },&0,&mut current,on(128));
    emit.batch::<FIXED>(0,0,on(4),(0,1,0),&[]);
    emit.batch::<FIXED>(1,u32::MAX,false,(2,4,1),&[(0,3)]);
    emit.batch::<FIXED>(0,0,on(4),(2,4,1),&[(2,6)]);
    let mut out=vec![i,draws as u32,current as u32,calls.get(),
        gpu.made[0].extra.as_ref().map_or(0,|e|e.calls.get())];
    for cmd in sink.commands {
        match cmd {
            Command::SetScissor(c)=>out.push(100+c as u32),
            Command::SetBindGroup(g,h)=>out.push(200+g*100+h),
            Command::SetPipeline(h)=>out.push(500+h),
            Command::SetVertexBuffer(0,16,0,32)=>out.push(600),
            Command::SetIndexBuffer(17,1,0,8)=>out.push(700),
            Command::Draw(a,b)=>out.extend([800,a.start,a.end,0,b.start,b.end]),
            Command::DrawIndexed(a,base,b)=>out.extend([900,a.start,a.end,base as u32,b.start,b.end]),
            _=>unreachable!(),
        }
    }
    out
}
