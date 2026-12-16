    fn query_frames(&self,mode:u32,target:u32)->i64 {
        let rows=self.frames.iter().enumerate().flat_map(|(i,(v,x,f,r))| {
            let handle=u32::try_from(i+1).unwrap();
            [v.as_ref().map_or(0,|_|handle),x.as_ref().map_or(0,|_|handle),
                *f as u32,r.map_or(0,|id|id.checked_add(1).unwrap())]
        }).collect::<Vec<_>>();
        crate::expr_k::web_expr_frames(&rows,0,self.frames.len().try_into().unwrap(),self.shift,mode,target).unwrap()
    }
    pub(crate) fn owner(&self,plan:&Plan,owner:Option<exact_plan::ArmsId>)->Checked<Self> {
        let target=owner.map_or(0,|id|plan.arm(id).region.0.checked_add(1).unwrap());
        let n=self.query_frames(0,target);
        if n == -4 {return Err("derive owner is outside its lexical scope".into());}
        Ok(Self{shift:n.try_into().unwrap(),timer_clock:false,..self.clone()})
    }
    pub(crate) fn frame_region(&self,depth:u64)->Option<exact_plan::RegionsId> {
        let id=u32::try_from(self.query_frames(3,depth.try_into().ok()?)).unwrap();
        id.checked_sub(1).map(exact_plan::RegionsId)
    }
    pub(crate) fn only_item_frame(&self,region:exact_plan::RegionsId)->bool {
        self.query_frames(1,region.0.checked_add(1).unwrap())==1
    }
    pub(crate) fn in_region_scope(&self,region:exact_plan::RegionsId)->bool {
        self.query_frames(2,region.0.checked_add(1).unwrap())==1
    }
    fn record_outer_item_read(&self,plan:&Plan,depth:u64) {
        let regions=self.frames.iter().map(|f|f.3.map_or(0,|r|r.checked_add(1).unwrap())).collect::<Vec<_>>();
        let mut edges=vec![0;2*regions.len()];
        let n=crate::expr_k::web_expr_outer_reads(&regions,self.shift,depth.try_into().unwrap_or(u32::MAX),
            plan.facts.flat_view.get(),&mut edges).unwrap();
        let len=usize::try_from(n).unwrap();
        if len>0 {
            plan.facts.outer_item_reads.borrow_mut().extend(edges[..2*len].chunks_exact(2)
                .map(|e|(exact_plan::RegionsId(e[0]-1),exact_plan::RegionsId(e[1]-1))));
        }
    }
