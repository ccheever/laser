    fn cache_key(&self,f:&MeasuredBlockFrame,ctx:&StepContext<'_>)->Option<crate::inline_cache::PreparedCacheKey>{
        let d=issue(cache_row(self,f));
        (d[0]!=0).then(||crate::inline_cache::PreparedCacheKey{block_node:ctx.node,run_index:self.run_index,
            block_epoch:ctx.tree.epoch(ctx.node),text_digest:self.text_digest,source_len:self.source,env_revision:f.space.env.0,
            direction:ctx.tree.style(ctx.node).writing.direction,tab_size_bits:(d[1] as u64)<<32})
    }
    fn prepare(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,budget:&mut Budget,active:bool)->Option<FrameStep>{
        let key=self.cache_key(f,ctx);
        if !active{
            let mut row=prepare_row(self,f);
            let d=issue(row);
            if d[0]!=0{return Some(FrameStep::Refuse(LayoutRefusal::UnlinkedSolver("text-indent")))}
            let settings=Settings{width:u(d[1]),direction:ctx.tree.style(ctx.node).writing.direction,
                vertical_calc:self.vertical_calc.as_slice().into(),
                #[cfg(debug_assertions)]omitted:f.omitted_place(),..Default::default()};
            let hit=key.and_then(|k|ctx.inline_cache?.with_if_present::<crate::inline_cache::PreparedCoreCache,_>(|c|c.get(k)).flatten())
                .filter(|core|{
                    row[9]=(core.styles.as_slice()==self.styles.as_slice()) as u32;
                    row[10]=(core.direction==settings.direction) as u32;
                    row[11]=core.itemization.boxes.len() as u32;
                    issue(row)[3]!=0
                });
            if let Some(core)=hit{
                let resolved=match Prepared::resolve_settings(&self.styles,settings,f.metrics.inner(0),Some(ctx.tree.calc_table())){
                    Ok(v)=>v,Err(reason)=>return Some(FrameStep::Refuse(reason))
                };
                let mut prepared=Prepared::from_core(core,resolved,BreakFilter::Layout);
                match d[2]{0=>(),1=>prepared.set_filter(BreakFilter::MinContent),_=>prepared.set_filter(BreakFilter::MaxContent)}
                let _=core::mem::take(&mut self.items);self.minimum_items=None;
                self.prepared=Some(prepared);return None
            }
            let items=if d[2]==1{self.minimum_items.take().unwrap()}else{core::mem::take(&mut self.items)};
            let io=alloc::rc::Rc::new(crate::shaper::PreparationReply::new(ctx.node,ctx.arena.clone()));
            self.shaper.preparation=Some(io.clone());
            let available=match d[2]{0=>None,1=>Some(Available::MinContent),_=>Some(Available::MaxContent)};
            match Preparation::new(items,self.styles.clone(),settings,core::mem::take(&mut self.shaper),f.metrics.inner(0),
                ctx.tree.calc_table(),available,ctx.arena.clone()){
                Ok(job)=>self.preparing=Some((job,io)),Err(reason)=>return Some(FrameStep::Refuse(reason))
            }
        }
        let (job,io)=self.preparing.as_mut().unwrap();
        let Ready::Ready(result)=job.step(budget) else{
            let post=io.take_post();
            self.waiting=issue(packet(&[23,0,0,0,0,0,0,0,0,post.is_some() as u32]))[6]!=0;
            return Some(post.unwrap_or(FrameStep::Continue))
        };
        self.preparing=None;
        let (p,shaper)=match result{Ok(pair)=>pair,Err(reason)=>return Some(FrameStep::Refuse(reason))};
        self.shaper=shaper;self.shaper.preparation=None;
        let d=issue(packet(&[17,0,0,0,0,0,0,0,0,0,0,p.itemization.boxes.len() as u32,
            p.shape_failure.is_some() as u32,ctx.provisional.is_some() as u32,p.styles.len() as u32,self.piece_indices.len() as u32]));
        self.piece_indices.reserve(d[5] as usize);
        if d[4]!=0{
            if let Some((key,slot))=key.zip(ctx.inline_cache){
                let old=slot.with_or_init(crate::inline_cache::PreparedCoreCache::default,|c|c.insert(key,p.core.clone()));
                if !old.is_empty(){ctx.arena.retire_values(old);}
            }
        }
        self.prepared=Some(p);None
    }
    pub fn step(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,budget:&mut Budget,scan:&mut ScanText<'_>)->InlineStep{
        loop{
            let d=issue(phase(self,f));
            match d[0]{
                1=>{
                    let (mut child,restart)=self.placing.take().unwrap();
                    let reply=child.step(f,ctx);
                    let t=issue(packet(&[23,matches!(f.phase,Phase::Children) as u32,restart as u32,self.committed as u32]));
                    if t[0]!=0{f.phase=Phase::Inline}
                    else{self.placing=Some((child,restart))}
                    if t[1]!=0{
                        if let Some(p)=&self.prepared{self.job=p.job();}
                        self.balanced=None;self.replay=t[2] as usize;
                    }
                    return InlineStep::Work(reply)
                }
                2=>{
                    let shifts=self.shifts.get_or_insert_with(Default::default);
                    let p=self.prepared.as_ref().unwrap();
                    match shifts.advance(f,ctx,p){
                        Ok(true)=>(),Ok(false)=>return InlineStep::Work(FrameStep::Continue),
                        Err(e)=>return InlineStep::Work(e.into())
                    }
                    match self.emit.as_mut().unwrap().step(f,ctx,&self.fragments,&mut self.piece_indices,p,&self.box_edges,
                        shifts,&mut self.shaper,budget){
                        Ok(true)=>self.emit=None,Ok(false)=>(),Err(e)=>return InlineStep::Work(e.into())
                    }
                    return InlineStep::Work(FrameStep::Continue)
                }
                3=>match self.collect(f,ctx,scan){
                    Ok(Some(step))=>return InlineStep::Work(step),Ok(None)=>(),Err(e)=>return InlineStep::Work(e.into())
                },
                4=>{
                    if d[1]!=0{self.shaper.services=f.font_services.take();self.shaper.releases=Some(ctx.arena.clone());}
                    self.configured=self.shaper.configure(&self.styles,self.configured,f.space.env,ctx.tree.epoch(ctx.node));
                    if issue(phase(self,f))[0]==4{return InlineStep::Work(FrameStep::Continue)}
                }
                5=>{
                    if d[1]!=0{
                        if !self.preparing.as_ref().unwrap().1.receive(ctx.shaping){return InlineStep::Work(FrameStep::Continue)}
                    }else{self.shaper.deliver(ctx.shaping)}
                    self.waiting=false;
                }
                6=>{
                    let (mut cursor,mut kept)=self.min_filter.take().unwrap();
                    let p=self.prepared.as_mut().unwrap();
                    if p.switch_to_min_intrinsic_step(&mut cursor,&mut kept,budget){self.job=p.job()}
                    else{self.min_filter=Some((cursor,kept))}
                    return InlineStep::Work(FrameStep::Continue)
                }
                7=>if let Some(v)=self.prepare(f,ctx,budget,d[1]!=0){return InlineStep::Work(v)},
                8=>{self.bands.add(f.rects()[self.indexed]);self.indexed=d[1] as usize;return InlineStep::Work(FrameStep::Continue)}
                9=>break,
                _=>unreachable!()
            }
        }
        let p=self.prepared.as_ref().unwrap();
        let rects=f.rects();
        let balance=f.held.as_ref().and_then(|v|v.downcast_ref::<Held>()).and_then(|h|h.balance);
        let mut row=bands_row(self,f,balance.is_some());
        row[11]=budget.remaining;row[12]=w(self.job.block);
        let mode=issue(row);
        let origin=point(u(mode[0]),u(mode[1]));
        let bands=|top:U,bottom:U|if mode[2]!=0{f.shape_bands.unwrap()(rects,origin,top,bottom,p.settings.width)}
            else{self.bands.free(origin,top,bottom,p.settings.width,p.settings.direction)};
        let result=match mode[3]{
            0=>self.job.next(p,&mut self.shaper,None,budget),
            1=>self.balanced.get_or_insert_with(Default::default).next(p,&mut self.shaper,balance.unwrap(),budget),
            _=>{
                let mut probe=Budget::new(mode[4]);
                let response=self.job.next(p,&mut self.shaper,Some(&bands),&mut probe);
                let paid=issue(packet(&[25,budget.remaining,budget.spent,probe.spent]));
                budget.remaining=paid[1];budget.spent=paid[2];
                row[13]=response.is_pending() as u32;row[14]=w(self.job.block);
                let check=issue(row);
                if check[5]!=0{
                    if let Some(next)=self.bands.next_bottom(u(check[6])){
                        row[15]=1;row[16]=w(next);self.job.block=u(issue(row)[7]);
                    }
                }
                response
            }
        };
        let d=issue(line_row(self,f,&result));
        self.replay=d[1] as usize;self.committed=d[2] as usize;
        match d[0]{
            0|2=>(),
            1=>{self.waiting=true;return InlineStep::Work(self.shaper.batch(ctx.node))}
            3|6=>{
                let (_,node)=self.deferred.pop_front().unwrap();
                match Child::new(f,ctx,node){
                    Ok(child)=>self.placing=Some((child,d[0]==3)),Err(e)=>return InlineStep::Work(e.into())
                }
            }
            4=>{
                let Ready::Ready(Some(line))=result else{unreachable!()};
                let indent=p.settings.indent;
                let (width,float)=if self.min_pass{(p.minimum_line_width(&line),Z)}
                    else{(line.used,self.inline_line_float_width(ctx,line.source.start,line.source.end,!line.forced))};
                self.intrinsic_width=u(issue(packet(&[20,self.min_pass as u32,self.committed as u32,w(indent),w(width),w(float),w(self.intrinsic_width)]))[0]);
            }
            5=>{
                let Ready::Ready(Some(line))=result else{unreachable!()};
                #[cfg(debug_assertions)]
                {budget.layout_work.line_boxes+=1;}
                let dir=p.line_direction(&line);
                let mut payload=output_row(self,f,&line,dir);
                let mut v=issue(payload);
                if v[2]!=0{
                    if let Some(&(_,right))=bands(line.block,u(v[3])).first(){
                        payload[6]=1;payload[7]=w(right);v=issue(payload);
                    }
                }
                self.emit=Some(crate::line_output::LineOutput::new(f,line,self.start,u(v[0]),v[1]!=0,dir));
            }
            7=>return self.finish_pass(f,ctx),
            _=>unreachable!()
        }
        InlineStep::Work(FrameStep::Continue)
    }
    fn inline_line_float_width(&mut self,ctx:&StepContext<'_>,begin:usize,end:usize,include:bool)->U{
        let dir=ctx.tree.style(ctx.node).writing.direction;
        let mut v=issue(float_row(self.leading_float_run,self.leading_float_peak,self.committed));
        if v[4]!=0{self.leading_float_run=[Z;2];self.leading_float_peak=Z;}
        let mut next=0;
        for &(at,n,max) in &self.inline_floats{
            v=issue(float_node([u(v[0]),u(v[1])],u(v[2]),at,begin,end,include,ctx.tree.style(n),dir,max));
            if v[3]==0{break}
            next+=1;
        }
        self.inline_floats.drain(..next);
        u(v[2])
    }
    fn finish_pass(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>)->InlineStep{
        let mut row=finish_row(self,f);
        if issue(row)[3]!=0{row[8]=w(self.inline_line_float_width(ctx,0,usize::MAX,true));}
        let d=issue(row);
        f.intrinsics.min_content=u(d[1]);f.intrinsics.max_content=u(d[2]);
        if d[0]==0{f.font_services=self.shaper.services.take();return InlineStep::Done}
        self.min_pass=true;self.intrinsic_width=Z;self.committed=0;self.shifts=None;
        if d[0]==2{self.prepared=None;self.job=LineJob::default();}
        else{self.min_filter=Some((0,0));}
        InlineStep::Work(FrameStep::Continue)
    }
}
