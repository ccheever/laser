    pub fn ensure_pipeline(&mut self,w:&mut Writer,i:usize,p:u32,slot:&Slot){
        if !k::rc_pipeline_lazy(slot.registered.pipelines[p as usize].lazy,false,self.deferred.waiting).unwrap(){
            return;
        }
        let scan=self.fault(RenderFault::LazyPipelineScan);
        let track=cfg!(debug_assertions);
        let mut result=PendingPipeline::default();
        if scan{
            for (owner,row) in self.lazy.iter_mut().enumerate(){
                result=k::rc_lazy_take(&mut self.deferred,row,owner==i,p,true,track).unwrap();
                if result.tag!=0{break}
            }
        }else{
            let row=self.lazy.get_mut(i).map_or(&mut [][..],Vec::as_mut_slice);
            result=k::rc_lazy_take(&mut self.deferred,row,true,p,false,track).unwrap();
        }
        if result.tag!=0{self.write_pipeline(w,i,p as usize,slot,result);}
    }

    fn write_pipeline(&self,w:&mut Writer,i:usize,p:usize,slot:&Slot,pending:PendingPipeline){
        let pipeline=&slot.registered.pipelines[p];
        let samples=self.pipeline_samples(&slot.registered,pipeline);
        let layout=Handle::new(pending.layout as u32,(pending.layout>>32) as u32);
        let shader=Handle::new(pending.shader as u32,(pending.shader>>32) as u32);
        let desc=self.describe(w,pipeline,layout,shader,pending.tag==2,samples);
        w.push(Command::CreateRenderPipeline(self.made[i].pipelines[p].handle,desc))
    }
}
