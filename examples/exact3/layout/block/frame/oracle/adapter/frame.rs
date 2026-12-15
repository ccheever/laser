impl BlockFrame{
    pub fn new(k:&QuestionKind)->Self{raw_frame::<true,true>(k,&frame_call(&[2,1]))}
    pub fn without_places(k:&QuestionKind)->Self{raw_frame::<true,false>(k,&frame_call(&[2,2]))}
    pub fn without_inline(k:&QuestionKind)->Self{raw_frame::<false,false>(k,&frame_call(&[2,3]))}
    pub fn with_paragraph_clamping(mut self)->Self{
        if fr(&[27,4,1])!=0{self.flow.inline=Some(inline::clamped_paragraph)}self
    }
    pub fn with_font_services(mut self,host:Box<dyn Shaper>)->Self{
        if fr(&[27,4,1])!=0{self.flow.font_services=Some(host)}self
    }
    #[cfg(debug_assertions)]
    pub fn omitting(mut self,rule:BlockRule)->Self{
        if fr(&[27,4,rule_code(rule)])!=0{self.flow.omitted=Some(rule)}self
    }
    pub fn with_block_alignment(mut self)->Self{
        if frame_call(&[2,5])[3]!=0{self.flow.justify=Some(&flow::ALIGNMENT)}self
    }
    pub fn with_inline_policies(mut self,bands:Option<BandResolver>,balance:Option<exact_text::lines::BalancePolicy>)->Self{
        let d=frame_call(&[27,4,bands.is_some() as u32,balance.is_some() as u32]);
        self.flow.shape_bands=if d[0]!=0{bands}else{None};
        self.flow.held=if d[1]!=0{Some(Box::new(inline::Held{balance,lookahead:None}))}else{None};self
    }
    fn scan_raw_text(slot:&mut Option<Box<TextScan>>,tree:&dyn LayoutTree,node:NodeKey)->Option<bool>{
        let mut fresh=TextScan::default();
        let active=slot.is_some();
        let result=slot.as_deref_mut().unwrap_or(&mut fresh).step(tree,node);
        match (active,fr(&[3,active as u32,flag(result)])){
            (false,1)=>*slot=Some(Box::new(fresh)),(_,0)=>*slot=None,_=>{}
        }
        result
    }
}
impl MeasuredBlockFrame{
    fn new(k:&QuestionKind)->Self{
        let d=frame_call(&initial_args(k));
        let (kind,space)=match (d[0],k){
            (0,QuestionKind::Layout(p))=>(QuestionTag::Layout,*p),
            (1,QuestionKind::Measure(p))=>(QuestionTag::Measure,*p),
            (2,QuestionKind::Intrinsic(i))=>(QuestionTag::Intrinsic,ConstraintSpace{
                writing:i.writing,env:i.env,percent_basis:i.percent_basis,
                fixed:[None,fopt(&d[2..]).map(|v|(v,Definite(true)))],ignore_own_size:[d[4]!=0,false],
                ignore_own_bounds:[d[5]!=0,false],..Default::default()}),
            _=>unreachable!()
        };
        Self{shape_bands:None,held:None,inline:None,follows:None,font_services:None,kind,space,metrics:Default::default(),
            phase:Phase::Init,index:0,inline_run_index:0,after_block:false,child:None,paragraph:None,justify:None,arena:None,
            #[cfg(debug_assertions)]exclusion_visits:0,#[cfg(debug_assertions)]exclusion_reported:0,
            children:Default::default(),extras:None,cursor:LayoutSum::ZERO,leading:Default::default(),resolved_leading:Z,
            pending:Default::default(),cleared_end_margin:false,adjoins:false,separate:false,has_content:false,preceding_block:false,
            own_text:false,width:Z,height:Z,baselines:Default::default(),intrinsics:Default::default(),float_run:[Z;2],
            float_run_peak:Z,lines:None,overflow:Default::default(),measured:d[1]!=0,independent:false,export_all_oof:false,
            #[cfg(debug_assertions)]unused_overflow_folds:0,#[cfg(debug_assertions)]aligned_records:0,
            #[cfg(debug_assertions)]omitted:None,#[cfg(debug_assertions)]place_reads:0,
            #[cfg(all(test,debug_assertions))]place_excess:None}
    }
    #[cfg(debug_assertions)]
    pub(crate) fn omitted_place(&self)->Option<exact_text::items::PlaceRule>{
        match (frame_call(&[4,omitted_code(self),0])[1],self.omitted){(1,Some(BlockRule::Place(p)))=>Some(p),_=>None}
    }
    pub(crate) fn applies(&self,r:BlockRule)->bool{fr(&[4,omitted_code(self),rule_code(r)])!=0}
    fn queries(&self)->FrameReply{
        let p=self.space.bfc_offset;
        frame_call(&[5,qtag(&self.kind),p.is_some() as u32,fo(p.map(|p|p.x)),fo(p.map(|p|p.y)),self.cursor.raw() as u32,(self.cursor.raw()>>32) as u32])
    }
    fn intrinsic(&self)->bool{self.queries()[0]!=0}
    fn origin(&self)->LayoutPoint{resume::pt(&self.queries()[1..])}
    fn cursor(&self)->U{fu(self.queries()[3])}
    pub(crate) fn extras(&mut self)->&mut BlockExtras{self.extras.get_or_insert_with(Box::default)}
    pub(crate) fn rects(&self)->&[ExclusionRect]{self.extras.as_deref().map_or(&[],|e|&e.rects)}
    pub(crate) fn walk(&self)->&[(NodeKey,usize)]{self.extras.as_deref().map_or(&[],|e|&e.walk)}
    pub(crate) fn scroll_content(&self)->Option<&ScrollContent>{self.extras.as_deref()?.scroll_content.as_ref()}
    pub(crate) fn scroll_content_mut(&mut self)->Option<&mut ScrollContent>{self.extras.as_deref_mut()?.scroll_content.as_mut()}
    fn hold(&mut self,ctx:&StepContext<'_>,id:FragmentId){ctx.arena.retain(id);self.extras().refs.push(id)}
    fn child_percent_basis(&self)->[Option<U>;2]{
        let d=frame_call(&basis_args(self));[fopt(&d),fopt(&d[2..])]
    }
    fn column_content(&self)->bool{frame_call(&basis_args(self))[4]!=0}
    fn child_space(&self,ctx:&StepContext<'_>,n:NodeKey)->ConstraintSpace{
        logical::orthogonal_child_space(ctx.tree.style(ctx.node).writing,self.child_percent_basis(),self.space.available,ctx.tree.style(n).writing,self.space.env)
    }
    fn ask_box(&self,ctx:&StepContext<'_>,node:NodeKey,p:ConstraintSpace)->FrameStep{Self::ask(ctx,node,&p,0,qtag(&self.kind))}
    fn ask_intrinsic(&self,ctx:&StepContext<'_>,node:NodeKey)->FrameStep{Self::ask(ctx,node,&self.child_space(ctx,node),1,0)}
    fn intrinsic_question(ctx:&StepContext<'_>,node:NodeKey,p:&ConstraintSpace)->FrameStep{Self::ask(ctx,node,p,2,0)}
    fn ask(ctx:&StepContext<'_>,node:NodeKey,p:&ConstraintSpace,op:u32,tag:u32)->FrameStep{
        let s=ctx.tree.style(node);
        let d=frame_call(&[32,s.display as u32,op,tag,ctx.tree.style(ctx.node).writing.mode as u32,s.writing.mode as u32,
            p.fixed[1].is_some() as u32,p.fixed[1].map_or(0,|v|v.1.0 as u32),fo(p.fixed[1].map(|v|v.0))]);
        let solver=match d[0]{0=>Solver::Block,1=>Solver::Flex,2=>Solver::Grid,3=>Solver::Table,_=>unreachable!()};
        let kind=match d[1]{0=>QuestionKind::Layout(*p),1=>QuestionKind::Measure(*p),2=>QuestionKind::Intrinsic(IntrinsicInput{
            writing:p.writing,epoch:ctx.tree.epoch(node),env:p.env,percent_basis:p.normalize_for(ctx.tree.deps(node),ctx.tree.hints(node)).percent_basis,
            definite_block:fopt(&d[2..]),ignore_preferred_inline_size:p.ignore_own_size[0],ignore_inline_bounds:p.ignore_own_bounds[0]}),_=>unreachable!()};
        FrameStep::Ask(Question{node,solver,kind})
    }
    fn exclusion_id(&mut self,ctx:&StepContext<'_>)->Option<ExclusionSpaceId>{
        let e=self.extras.as_deref();
        let d=frame_call(&[31,e.is_some() as u32,e.is_some_and(|x|x.dirty_exclusions) as u32,e.is_some_and(|x|x.owned_exclusions.is_some()) as u32]);
        match d[0]{
            1=>{
                let ex=self.extras();
                if d[1]!=0{ctx.arena.release_exclusions(ex.owned_exclusions.take().unwrap())}
                ex.owned_exclusions=ctx.arena.intern_exclusions(ExclusionSpace{rects:ex.rects.clone().into()});
                ex.dirty_exclusions=false;ex.owned_exclusions.or(self.space.exclusions)
            },
            2=>e.unwrap().owned_exclusions,_=>self.space.exclusions
        }
    }
    fn place(&mut self,ctx:&StepContext<'_>,id:FragmentId,offset:LayoutPoint){
        let writing=ctx.tree.style(ctx.node).writing;
        let (size,r,d)=ctx.arena.with(id,|f|{
            let s=ctx.tree.style(f.node);let r=f.overflow_for_parent(s);
            (f.size,r,frame_call(&position_args(self,r,s,writing.mode,!f.out_of_flow.is_empty())))
        });
        self.children.extend([(ctx.arena,PlacedChild{fragment:id,offset})]);
        match d[0]{
            1|2=>{
                let size_parent=LayoutSize{width:self.metrics.used(0,self.width),height:self.height};
                let port=ctx.tree.style(ctx.node).scrollport(size_parent);
                let axes=writing.reversed_physical_axes();
                let acc=self.scroll_content_mut().unwrap();
                if d[0]==1{acc.include_in_flow(r,offset,port,axes);}else{acc.include_positioned(r,offset,size,port,axes);}
            },
            3=>self.include_overflow(r,offset),_=>{}
        }
        if d[1]!=0{self.extras().bubbles.push_back(Bubble{fragment:ctx.arena.get(id),offset,index:0})}
    }
    fn include_overflow(&mut self,r:LayoutRect,p:LayoutPoint){
        let d=frame_call(&overflow_args(self,r,p));
        #[cfg(debug_assertions)]{self.unused_overflow_folds+=d[4]}
        self.overflow=resume::rect(&d);
    }
    fn baseline(&mut self,a:Option<U>,z:Option<U>,y:U){
        let d=frame_call(&baseline_args(self.baselines,a,z,y));
        self.baselines=Baselines{first:fopt(&d),last:fopt(&d[2..])}
    }
}
