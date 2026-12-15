// Wrap only the engine under test. The four test modules and engine library
// are compiled unchanged. Record the session's observed epoch separately.
mod transport { include!("transport.rs"); }
use transport::{pack,edges};
use std::io::Write;
use exact_engine_api::InsetViewport;
struct CoreEngine(exact_core_engine::CoreEngine);
impl std::ops::Deref for CoreEngine {
    type Target=exact_core_engine::CoreEngine;
    fn deref(&self)->&Self::Target {&self.0}
}
impl std::ops::DerefMut for CoreEngine {
    fn deref_mut(&mut self)->&mut Self::Target {&mut self.0}
}
fn trace(op:u32,input:&[u32],old:&[u32],v:Verdict,new:&[u32],before:u64,after:u64) {
    let mut file=std::fs::OpenOptions::new().append(true).create(true).open(std::env::var("CE_TRACE").unwrap()).unwrap();
    writeln!(file,"{}\t{op}\t{input:?}\t{old:?}\t{}\t{new:?}\t{before}\t{after}",
        std::thread::current().name().unwrap(),v as u32).unwrap();
}
impl CoreEngine {
    fn new(plan:&Plan, id:u64, host:exact_core_engine::HostInputs)->Result<Self,String>{
        let v=host.viewport;
        let e=Self(exact_core_engine::CoreEngine::new(plan,id,host)?);
        trace(0,&pack(ViewportSample::from_viewport(v)),&[],Verdict::Accepted,&pack(e.viewport_sample()),0,0);
        Ok(e)
    }
    fn capture(&mut self,op:u32,input:&[u32],call:impl FnOnce(&mut exact_core_engine::CoreEngine)->Verdict)->Verdict{
        let old=pack(self.viewport_sample());
        let before=self.viewport_layout_pass();
        let v=call(&mut self.0);
        trace(op,input,&old,v,&pack(self.viewport_sample()),before,self.viewport_layout_pass());
        v
    }
    fn resize_with_sample(&mut self,s:ViewportSample)->Verdict{
        self.capture(1,&pack(s),|e|e.resize_with_sample(s))
    }
    fn resize(&mut self,v:Viewport)->Verdict {
        self.capture(2,&pack(ViewportSample::from_viewport(v)),|e|e.resize(v))
    }
    fn resize_with_insets(&mut self,v:Viewport,i:SafeAreaInsets)->Verdict{
        self.capture(3,&pack(ViewportSample{safe_area:i,..ViewportSample::from_viewport(v)}),|e|e.resize_with_insets(v,i))
    }
    fn owner(&mut self,id:ContentOwnerId,report:Option<OwnerSample>,keys:Option<f32>)->Verdict{
        let r=report.unwrap_or_default();
        let mut row=vec![id.node,id.generation,report.is_some() as _,r.width.to_bits(),r.height.to_bits()];
        row.extend(edges(r.safe_area));
        row.extend([r.cover,keys.is_some() as _,keys.unwrap_or_default().to_bits()]);
        self.capture(4,&row,|e|match keys{
            Some(h)=>e.update_owner_with_keyboard(id,report,h),
            None=>e.update_owner(id,report)
        })
    }
    fn update_owner(&mut self,id:ContentOwnerId,r:Option<OwnerSample>)->Verdict{ self.owner(id,r,None) }
    fn update_owner_with_keyboard(&mut self,id:ContentOwnerId,r:Option<OwnerSample>,h:f32)->Verdict{self.owner(id,r,Some(h))}
}
