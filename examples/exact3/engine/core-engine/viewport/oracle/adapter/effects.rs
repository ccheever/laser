// Each call site holds its frame until the owner has consumed the reply.
#[derive(Default)]
struct Exchange([u64;9]);
impl Exchange {
    fn reply(&mut self, count:u32, value:u32, clock:u64)->u32 {
        let [serial,epoch,op,handle,..]=self.0;
        k::ce_viewport_reply(serial,epoch,op as _,handle as _,0,count,value,clock,&mut self.0).unwrap()
    }
    fn accept(&mut self)->u32 {self.reply(1,0,0)}
}

#[cfg(exact_tier2_text)]
pub(super) struct Tier2DriverHook {
    grants:[u32;3],
    exchange:Exchange,
    factory:Option<Box<dyn FnMut()->Box<dyn exact_core::layout_seam::LayoutDriver>>>,
    attach:Option<Box<dyn FnMut()->exact_core::layout_seam::ShaperAttachHook>>,
}
#[cfg(exact_tier2_text)]
impl Tier2DriverHook {
    pub(super) fn apply(&mut self, inputs:&mut SessionInputs) {
        let op=k::ce_viewport_hook(&self.grants,&mut self.exchange.0).unwrap();
        match (op,self.exchange.0[3]) {
            (1,1)=>inputs.driver_instance=Some(self.factory.as_mut().unwrap()()),
            (2,2)=>inputs.shaper_attach=Some(self.attach.as_mut().unwrap()()),
            _=>unreachable!()
        }
        assert_eq!(self.exchange.accept(),0);
    }
}
