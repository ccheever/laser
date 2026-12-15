impl MeasuredBlockFrame{
    fn peek(&mut self,ctx:&StepContext<'_>,scan:&mut ScanText<'_>)->FlowChild{
        let (parent,i)=self.walk().last().copied().unwrap_or((ctx.node,self.index));
        let n=ctx.tree.children(parent).get(i).copied();
        let mut r=[17,n.is_some() as u32,self.walk().len() as u32,n.map_or(0,|k|ctx.tree.style(k).display as u32),0];
        let mut action=fr(&r);
        if action==3{r[4]=flag(scan(ctx.tree,n.unwrap()));action=fr(&r)}
        match action{
            0=>FlowChild::End,
            1=>{self.extras().walk.pop();FlowChild::Advanced},
            2=>FlowChild::Box(n.unwrap()),
            3=>FlowChild::Advanced,
            4|5=>{self.bump();self.extras().walk.push((n.unwrap(),0));if action==5{FlowChild::Text(n.unwrap())}else{FlowChild::Advanced}},
            _=>unreachable!()
        }
    }
    pub(crate) fn inline_place(&self,s:&BoxStyle)->bool{
        fr(&[18,s.position as u32,s.hypothetical_inline as u32,self.applies(BlockRule::InlineStaticPosition) as u32])!=0
    }
    pub(crate) fn place_alignment(&self,ctx:&StepContext<'_>,n:NodeKey)->Result<Option<StaticPositionRect>,LayoutRefusal>{
        let s=ctx.tree.style(n);let p=ctx.tree.style(ctx.node);
        match fr(&[19,self.inline_place(s) as u32,self.applies(BlockRule::PlaceAlignedAboutItsPoint) as u32,
                self.justify.is_some() as u32,flow::requests_alignment(s,p) as u32]){
            0=>Ok(None),1=>(self.justify.unwrap().positioned)(s,p,Z),_=>Err(LayoutRefusal::UnlinkedSolver("block alignment"))
        }
    }
    fn opens_line(&mut self,ctx:&StepContext<'_>,n:NodeKey)->Option<bool>{
        match fr(&open_args(self,ctx.tree.style(n))){
            2=>(self.follows.unwrap())(self,ctx),v=>Some(v!=0)
        }
    }
    fn bump(&mut self){
        let d=frame_call(&[21,self.index as u32,self.walk().len() as u32,self.walk().last().map_or(0,|x|x.1 as u32)]);
        self.index=d[0] as usize;
        if let Some(p)=self.extras.as_deref_mut().and_then(|e|e.walk.last_mut()){p.1=d[1] as usize}
    }
    fn next(&mut self,ctx:&StepContext<'_>,scan:&mut ScanText<'_>)->FrameStep{
        let child=if self.own_text{FlowChild::Text(ctx.node)}else{self.peek(ctx,scan)};
        let (code,node,text,inline)=match child{
            FlowChild::Advanced=>(0,None,None,false),FlowChild::End=>(1,None,None,false),
            FlowChild::Box(n)=>(2,Some(n),None,is_inline(ctx.tree.style(n))),FlowChild::Text(n)=>(3,None,Some(n),false)
        };
        let mut row=[22,code,inline as u32,0,self.inline.is_some() as u32];
        let mut action=fr(&row);
        if action==2{row[3]=flag(self.opens_line(ctx,node.unwrap()));action=fr(&row)}
        match action{
            0|2=>return FrameStep::Continue,
            1=>{self.complete_flow(ctx);return FrameStep::Continue},
            3|4=>{
                self.independent=false;
                if action==4{return FrameStep::Refuse(LayoutRefusal::UnlinkedSolver("inline"))}
                (self.inline.unwrap())(self,ctx,text);return FrameStep::Continue
            },
            _=>{}
        }
        let n=node.unwrap();let s=ctx.tree.style(n);let parent=ctx.tree.style(ctx.node);
        let d=frame_call(&[23,self.independent as u32,self.walk().len() as u32,self.preceding_block as u32,self.after_block as u32,
            s.display as u32,qtag(&self.kind),self.justify.is_some() as u32,flow::requests_alignment(s,parent) as u32,
            s.position as u32,s.float as u32,resume::child_style_ok(s) as u32]);
        self.bump();
        self.independent=d[1]!=0;self.preceding_block=d[2]!=0;self.after_block=d[3]!=0;
        match d[0]{
            1=>return FrameStep::Refuse(LayoutRefusal::UnlinkedSolver("block alignment")),
            2=>{
                let writing=parent.writing;
                let query=oof_args(self,writing,false);
                let mut aligned=if frame_call(&query)[3]!=0{
                    match (self.justify.unwrap().positioned)(s,parent,fu(query[5])){Ok(v)=>v,Err(e)=>return FrameStep::Refuse(e)}
                }else{None};
                let v=frame_call(&oof_args(self,writing,aligned.is_some()));
                if v[2]!=0{
                    let a=aligned.as_mut().unwrap();core::mem::swap(&mut a.size.width,&mut a.size.height);a.align.swap(0,1)
                }
                self.extras().pending_oof.push_back(OutOfFlow{node:n,static_position:resume::pt(&v),static_writing:writing,
                    containing_block:None,static_rect:aligned});
            },
            3=>{self.phase=Phase::Intrinsic(n);return self.ask_intrinsic(ctx,n)},
            4=>{
                let c=match Child::new(self,ctx,n){Ok(c)=>c,Err(e)=>return e.into()};
                match self.child.as_deref_mut(){Some(v)=>*v=c,None=>self.child=Some(Box::new(c))}
                self.phase=Phase::Flow
            },
            _=>{}
        }
        FrameStep::Continue
    }
}
