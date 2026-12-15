impl MeasuredBlockFrame {
    fn advance(&mut self,ctx:&mut StepContext<'_>,budget:&mut Budget,scan:&mut ScanText<'_>)->FrameStep{
        let d=frame_call(&advance_args(self));
        match d[0] {
            0=>return self.init(ctx,scan),
            1|2=>return self.step_resume(ctx,d[0]==2),
            3=>return self.next(ctx,scan),
            4=>{
                let FrameAnswer::Layout(id)=ctx.child.unwrap().unwrap() else{unreachable!()};
                let f=ctx.arena.get(id);
                let size=logical::logical_size(ctx.tree.style(ctx.node).writing,f.size);
                match fr(&[26,4,fw(size[0]),fw(self.metrics.used(0,Z))]){
                    1=>return FrameStep::Finish(FrameAnswer::Layout(ctx.arena.insert(Fragment{key:ctx.key.unwrap(),..(*f).clone()}))),
                    3=>self.phase=Phase::Children,_=>unreachable!()
                }
            }
            5=>{
                let FrameAnswer::Intrinsic(s)=ctx.child.unwrap().unwrap() else{unreachable!()};
                if let Err(e)=self.natural(ctx,s){return e.into()}
                self.phase=Phase::Children;
            }
            6=>{
                let mut p=self.paragraph.take().unwrap();
                let result=p.step(self,ctx,budget,scan);
                match fr(&[26,6,0,0,matches!(result,InlineStep::Work(_)) as u32]){
                    2=>{self.paragraph=Some(p);let InlineStep::Work(step)=result else{unreachable!()};return step}
                    3=>self.phase=Phase::Children,_=>unreachable!()
                }
            }
            7=>{
                let mut c=self.child.take().unwrap();
                let result=c.step(self,ctx);self.child=Some(c);return result
            }
            8=>{
                let Phase::Intrinsic(n)=self.phase else{unreachable!()};
                let sizes=match ctx.child.unwrap().unwrap(){
                    FrameAnswer::Intrinsic(s)=>s,
                    FrameAnswer::Layout(id)=>{
                        let w=ctx.tree.style(ctx.node).writing;
                        let u=ctx.arena.with(id,|f|logical::logical_size(w,f.size)[0]);
                        MinMaxSizes{min_content:u,max_content:u}
                    }
                };
                if let Err(e)=self.record_intrinsic_child(ctx,n,sizes){return e.into()}
                self.phase=Phase::Children
            }
            9=>{
                let mut a=core::mem::take(&mut self.extras().alignment);
                if fr(&[26,9,0,0,0,a.step(self) as u32])==4{self.after_flow(ctx)}
                self.extras().alignment=a
            }
            10=>return self.position_step(ctx),
            11=>return self.publish(ctx,budget),
            12=>ctx.arena.release(self.extras().refs.pop().unwrap()),
            13=>{
                let ex=self.extras();
                let b=ex.bubbles.front_mut().unwrap();
                ex.pending_oof.push_back(b.fragment.out_of_flow[b.index].forwarded(b.offset,&b.fragment,ctx.tree));
                b.index=d[1] as usize;
                if d[2]!=0{ex.bubbles.pop_front();}
            }
            14=>return FrameStep::Finish(FrameAnswer::Layout(self.extras().root.take().unwrap())),
            _=>unreachable!()
        }
        FrameStep::Continue
    }
}
impl SolverFrame for BlockFrame {
    fn prepare_for_pool(&mut self)->bool{self.text_checkpoint=None;self.flow.prepare_for_pool()}
    fn recycle(&mut self,node:NodeKey,kind:&QuestionKind)->bool{self.text_checkpoint=None;self.flow.recycle(node,kind)}
    fn allows_cold_inline_dispatch(&self)->bool{self.flow.allows_cold_inline_dispatch()}
    fn finished_children(&self,run:CompletedChildren<'_>){self.flow.finished_children(run)}
    fn resume(&mut self,saved:&SavedChildren<'_>)->bool{self.flow.resume(saved)}
    fn try_answer_inline(&self,k:&QuestionKind,c:&StepContext<'_>,b:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{self.flow.try_answer_inline(k,c,b)}
    fn try_answer_cold_inline(&self,k:&QuestionKind,c:&StepContext<'_>,x:&mut ColdContext<'_>,b:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{self.flow.try_answer_cold_inline(k,c,x,b)}
    fn step(&mut self,c:&mut StepContext<'_>,b:&mut Budget)->FrameStep{
        let slot=&mut self.text_checkpoint;
        self.flow.step_with_text(c,b,&mut |tree,n|Self::scan_raw_text(slot,tree,n))
    }
}
impl SolverFrame for MeasuredBlockFrame{
    fn prepare_for_pool(&mut self)->bool{
        if fr(&[27,0,self.held.is_some() as u32])==0{return false}
        self.arena=None;self.extras=None;self.lines=None;self.paragraph=None;self.children=ChildList::default();true
    }
    fn recycle(&mut self,_:NodeKey,k:&QuestionKind)->bool{
        let d=frame_call(&[27,1,self.justify.is_some() as u32,self.export_all_oof as u32,self.shape_bands.is_some() as u32,
            self.inline.is_some() as u32,self.follows.is_some() as u32,self.font_services.is_some() as u32,self.child.is_some() as u32,omitted_code(self)]);
        let mut next=Self::new(k);
        if d[1]!=0{next.justify=self.justify}
        next.export_all_oof=d[2]!=0;
        if d[3]!=0{next.shape_bands=self.shape_bands}
        if d[4]!=0{next.inline=self.inline}
        if d[5]!=0{next.follows=self.follows}
        if d[6]!=0{next.font_services=self.font_services.take()}
        if d[7]!=0{next.child=self.child.take()}
        #[cfg(debug_assertions)]
        if d[8]!=0{next.omitted=self.omitted}
        *self=next;d[0]!=0
    }
    fn try_answer_inline(&self,kind:&QuestionKind,ctx:&StepContext<'_>,budget:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{
        if fr(&[27,2,omitted_code(self)])==0{return None}
        geometry::try_answer_empty_block(kind,ctx,budget)
    }
    fn allows_cold_inline_dispatch(&self)->bool{fr(&[27,2,omitted_code(self)])!=0}
    fn finished_children(&self,run:CompletedChildren<'_>){if fr(&[27,3,self.independent as u32])!=0{run.keep()}}
    fn resume(&mut self,saved:&SavedChildren<'_>)->bool{self.try_resume(saved)}
    fn try_answer_cold_inline(&self,kind:&QuestionKind,ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,budget:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{
        if fr(&[27,2,omitted_code(self)])==0{return None}
        simple_inline::try_answer_cold_block(kind, ctx, cold, budget)
    }
    fn step(&mut self,ctx:&mut StepContext<'_>,budget:&mut Budget)->FrameStep{self.step_with_text(ctx,budget,&mut |_,_|Some(false))}
}
impl MeasuredBlockFrame{
    fn step_with_text(&mut self,ctx:&mut StepContext<'_>,budget:&mut Budget,scan:&mut ScanText<'_>)->FrameStep{
        let mut steps=0;
        while fr(&[28,steps,budget.remaining,budget.remaining,1])!=0{
            let before=budget.remaining;
            #[cfg(debug_assertions)]
            let prior=(self.scroll_content().map_or(0,|s|s.visits()),self.aligned_records);
            let result=self.advance(ctx,budget,scan);
            #[cfg(debug_assertions)]
            {
                let w=&mut budget.layout_work;
                let d=frame_call(&[29,w.scroll_rectangles,prior.0,self.scroll_content().map_or(0,|s|s.visits()),core::mem::take(&mut self.unused_overflow_folds),
                    w.aligned_block_records,prior.1,self.aligned_records,w.exclusion_visits,self.exclusion_visits,self.exclusion_reported,
                    w.positioned_place_reads,core::mem::take(&mut self.place_reads)]);
                w.scroll_rectangles=d[0];w.aligned_block_records=d[1];w.exclusion_visits=d[2];self.exclusion_reported=d[3];w.positioned_place_reads=d[4];
            }
            let d=frame_call(&[28,steps,before,budget.remaining,matches!(result,FrameStep::Continue) as u32]);
            steps=d[0];
            if d[1]!=0{budget.charge(d[1]);}
            if d[3]==0{return result}
        }
        FrameStep::Continue
    }
}
impl Drop for MeasuredBlockFrame{
    fn drop(&mut self){
        let d=frame_call(&drop_args(self));
        let Some(arena)=&self.arena else{return};
        if let Some(ex)=self.extras.as_deref_mut(){
            if d[0]!=0{
                let held=arena.clone();
                let refs=core::mem::take(&mut ex.refs).into_iter();
                arena.retire_values(refs.map(move |id|held.release(id)));
            }
            if d[1]!=0{arena.release(ex.root.take().unwrap())}
            if d[2]!=0{arena.release_exclusions(ex.owned_exclusions.take().unwrap())}
        }
        if d[3]!=0{self.lines.as_mut().unwrap().retire(arena)}
    }
}
