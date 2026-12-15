impl MeasuredBlockFrame{
    fn natural(&mut self,ctx:&StepContext<'_>,sizes:MinMaxSizes)->Result<(),UnitDiagnostic>{
        let style=ctx.tree.style(ctx.node);
        let calc=ctx.tree.calc_table();
        let (v,def)=self.metrics.resolve_natural_width(style,&self.space,calc,sizes)?;
        let mut p=self.space;
        p.fixed[0]=Some((v,Definite(def)));
        self.metrics=Metrics::new(style,&p,calc)?;
        Ok(())
    }
    fn init(&mut self,ctx:&StepContext<'_>,scan:&mut ScanText<'_>)->FrameStep{
        let s=ctx.tree.style(ctx.node);
        let action=fr(&admission(&self.space,s));
        match action{
            0=>return FrameStep::Refuse(LayoutRefusal::UnsupportedSpace),
            1=>{self.arena=Some(ctx.arena.clone());self.phase=Phase::Publish;return FrameStep::Continue},
            _=>{}
        }
        let Some(own)=scan(ctx.tree,ctx.node) else{return FrameStep::Continue};
        self.own_text=own;
        self.arena=Some(ctx.arena.clone());
        self.metrics=match action{
            2=>match Metrics::new(s,&self.space,ctx.tree.calc_table()){Ok(m)=>m,Err(e)=>return e.into()},
            3=>return FrameStep::Refuse(LayoutRefusal::UnsupportedSpace),
            4=>{let Available::Definite(v)=self.space.available[0] else{unreachable!()};Metrics::column_content(v)},
            _=>unreachable!()
        };
        let root=ctx.tree.parent(ctx.node).is_none();
        let len=ctx.tree.children(ctx.node).len();
        let row=init_args(self,root,len,s,action==4);
        let d=frame_call(&row);
        self.separate=d[0]!=0;
        if d[1]!=0{
            let id=self.space.exclusions.unwrap();
            let ex=self.extras();
            ex.rects=ctx.arena.exclusions(id).rects.into_vec();
            let mut index=0;
            while let Some(r)=ex.rects.get(index){
                let [a,b]=ex.clear_bottom;
                let v=frame_call(&[12,index as u32,ex.rects.len() as u32,r.side as u32,fw(r.rect.y),fw(r.rect.height),
                    a.is_some() as u32,fo(a),b.is_some() as u32,fo(b)]);
                if v[0]==0{break}
                ex.clear_bottom[v[1] as usize]=Some(fu(v[2]));index=v[3] as usize;
            }
        }
        self.leading=self.space.margin_strut;self.resolved_leading=fu(d[2]);
        self.adjoins=d[3]!=0;self.pending=resume::pair(&d[4..]);self.cursor=resume::wide(&d[6..]);
        if d[8]!=0{self.extras().scroll_content=Some(Default::default())}
        if d[9]!=0{self.extras().alignment=content_alignment::Alignment::new(s)}
        let eligible=if d[10]!=0{resume::container(&self.metrics,s,&self.space,self.separate)}else{false};
        let state=frame_call(&[33,d[10],eligible as u32,row[16]]);
        self.independent=state[0]!=0;
        if state[2]!=0{self.extras().resume=None}
        if state[1]==1{self.phase=Phase::Resume;return FrameStep::Continue}
        self.children=ChildList::with_hint(len);
        self.phase=Phase::Children;
        let v=frame_call(&leaf_args(self,s,len==0));
        match v[0]{
            1|2=>{
                if v[0]==2{
                    let edge=self.metrics.edges[0];
                    if let Err(e)=self.natural(ctx,MinMaxSizes{min_content:edge,max_content:edge}){return e.into()}
                }
                self.complete_flow(ctx);
            },
            3=>{
                let mut p=self.space;p.available[0]=Available::MaxContent;
                self.phase=Phase::MaxMeasure;return self.ask_box(ctx,ctx.node,p)
            },
            4=>{
                self.phase=Phase::NaturalWidth;
                let p=&self.space;
                let kind=QuestionKind::Intrinsic(IntrinsicInput{writing:p.writing,env:p.env,epoch:ctx.tree.epoch(ctx.node),
                    percent_basis:p.percent_basis,definite_block:p.fixed[1].map(|x|x.0),ignore_preferred_inline_size:v[1]!=0,
                    ignore_inline_bounds:v[2]!=0});
                return FrameStep::Ask(Question{node:ctx.node,solver:Solver::Block,kind})
            },
            _=>{}
        }
        FrameStep::Continue
    }
    fn complete_flow(&mut self,ctx:&StepContext<'_>){
        let mut v=frame_call(&end_args(self,Z));
        if v[1]!=0{
            let padding=logical::physical_axis_sides(ctx.tree.style(ctx.node).writing,self.metrics.padding)[1][1];
            v=frame_call(&end_args(self,padding));
            self.scroll_content_mut().unwrap().include_block_flow_end(resume::wide(&v[2..]));
        }
        self.height=self.metrics.used(1,fu(v[0]));
        let free=fu(fr(&[15,fw(self.height),fw(self.metrics.edges[1]),v[0]]));
        match self.extras.as_deref_mut().map(|e|e.alignment.begin(free)){
            Some(true)=>self.phase=Phase::AlignContent,_=>self.after_flow(ctx)
        }
    }
    fn after_flow(&mut self,ctx:&StepContext<'_>){
        let writing=ctx.tree.style(ctx.node).writing;
        if fr(&[16,writing.mode as u32])!=0{
            let size=logical::final_physical_size(writing,self.metrics.used(0,self.width),self.height);
            let mut pending=self.extras.as_deref_mut().map(|e|core::mem::take(&mut e.pending_oof)).unwrap_or_default();
            logical::finalize_vertical_flow(writing,size,&mut self.children,&mut pending,ctx.arena,ctx.tree);
            if !pending.is_empty(){self.extras().pending_oof=pending}
        }
        let n=self.extras.as_deref().map_or(0,|e|e.pending_oof.len());
        self.phase=match frame_call(&[16,writing.mode as u32,n as u32])[1]{10=>Phase::Position,11=>Phase::Publish,_=>unreachable!()};
    }
}
