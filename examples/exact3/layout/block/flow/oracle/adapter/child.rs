fn unit(x:i32)->U{U::from_raw(x)}
fn strut(positive:i32,negative:i32)->MarginStrut{MarginStrut{positive:unit(positive),negative:unit(negative)}}
fn pt(x:i32,y:i32)->LayoutPoint{LayoutPoint{x:unit(x),y:unit(y)}}
impl Turn {
    fn call(self)->Self {
        let mut row=self.pack();
        assert!(lb_native::lb_flow_turn(&mut row,cfg!(debug_assertions)).unwrap());
        Self::unpack(&row)
    }
    fn into_child(self,node:NodeKey,mut space:ConstraintSpace,m:LayoutSides,exports:Vec<ExclusionRect>)->Child {
        space.new_formatting_context=self.bfc;
        Child{
            node,space,m,exports,
            stage:match self.stage {
                0=>Stage::Clear,1=>Stage::Intrinsic,2=>Stage::Band,3=>Stage::Layout,
                4=>Stage::Receive,5=>Stage::Export,_=>unreachable!(),
            },
            strut:strut(self.positive,self.negative),
            bfc:self.bfc,float:self.floating,adjoins:self.adjoins,
            clearance:self.has_clear.then_some(unit(self.clearance)),
            clears:self.clears,base:unit(self.base),y:unit(self.y),x:unit(self.x),
            scan:self.scan as usize,l:unit(self.left),r:unit(self.right),
            next:self.has_next.then_some(unit(self.next_y)),required:unit(self.required),
            preferred:self.has_preferred.then_some(unit(self.preferred)),
            inline_limits:[unit(self.min_inline),unit(self.max_inline)],probe_height:unit(self.probe),
            assumed:self.assumed.then_some((unit(self.assumed_y),self.assumed_has_id.then_some(ExclusionSpaceId(self.assumed_id)),self.assumed_collapse)),
            attempts:self.attempts as usize,export_origin:pt(self.export_x,self.export_y),
            justify:unpack_justify(self.justify)
        }
    }
    fn update(&self,f:&mut MeasuredBlockFrame){
        f.pending=strut(self.pending_p,self.pending_n);
        f.leading=strut(self.leading_p,self.leading_n);
        f.resolved_leading=unit(self.resolved);
        f.cursor=LayoutSum::from_raw(self.cursor);
        f.width=unit(self.extent);
        f.adjoins=self.parent_adjoins;
        f.cleared_end_margin=self.cleared;
        f.has_content=self.content;
        f.measured=self.measured;
        if self.publish {
            let ex=f.extras();
            ex.float_top=self.has_top.then_some(unit(self.float_top));
            ex.float_bottom=unit(self.float_bottom);
            ex.clear_bottom=[self.has_left.then_some(unit(self.bottom_left)),self.has_right.then_some(unit(self.bottom_right))];
            let side=match self.ex_side {
                1=>FloatSide::Left,2=>FloatSide::Right,3=>FloatSide::InlineStart,4=>FloatSide::InlineEnd,0=>FloatSide::None,_=>unreachable!()
            };
            ex.rects.push(ExclusionRect{rect:LayoutRect{x:unit(self.ex_x),y:unit(self.ex_y),width:unit(self.ex_w),height:unit(self.ex_h)},side});
            ex.dirty_exclusions=true;
        }
    }
}
impl Child {
    pub fn new(f:&MeasuredBlockFrame,ctx:&StepContext<'_>,node:NodeKey)->Result<Self,UnitDiagnostic>{
        let s=ctx.tree.style(node);
        let mut space=f.child_space(ctx,node);
        let parent=ctx.tree.style(ctx.node);
        let m=block_margins(s,space.percent_basis[0],ctx.tree.calc_table())?;
        let j=f.justify.and_then(|table|(table.block)(s,parent));
        let mut t=Turn::inputs(f,s,parent,&space,m,j);
        t.separate=separate(s);
        t.measured_leaf=ctx.tree.has_measured_leaf(node);
        if !t.aligned_rule { t.is_aligned=aligned(s,ctx.tree.text_style(node),j); }
        let mut a=t.call();
        if a.metric_request {
            let mut measure=space.clone();
            measure.new_formatting_context=a.bfc;
            measure.available[0]=Available::MaxContent;
            t.metrics(&Metrics::new(s,&measure,ctx.tree.calc_table())?);
            a=t.call();
        }
        space.new_formatting_context=a.bfc;
        Ok(a.into_child(node,space,m,vec![]))
    }
    pub fn step(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>)->FrameStep{
        let s=ctx.tree.style(self.node);
        let p=ctx.tree.style(ctx.node);
        let mut t=Turn::start(self,f,s,p);
        let mut id=None;
        let mut baselines=Baselines::default();
        let mut size=LayoutSize::default();
        match self.stage {
            Stage::Intrinsic=> match ctx.child.unwrap().unwrap(){
                FrameAnswer::Intrinsic(v)=>{t.min_content=v.min_content.raw();t.max_content=v.max_content.raw();}
                FrameAnswer::Layout(i)=>{
                    let inline=ctx.arena.with(i,|frag|logical::logical_size(p.writing,frag.size)[0]);
                    t.min_content=inline.raw();t.max_content=inline.raw();
                }
            },
            Stage::Receive=>{
                let FrameAnswer::Layout(i)=ctx.child.unwrap().expect("completed block child answer") else{ unreachable!() };
                id=Some(i);
                ctx.arena.with(i,|frag|{
                    baselines=frag.baselines;
                    size=frag.size;
                    t.fragment(size,frag.bfc_block_offset,frag.exclusions_out,frag.self_collapsing,frag.proof,frag.end_margin_strut)
                });
            },
            _=>{}
        }
        let mut a=t.call();
        if a.band_request {
            #[cfg(debug_assertions)] {f.exclusion_visits+=1;}
            let ex=f.extras.as_deref_mut().unwrap();
            for i in ex.indexed_edges..a.indexed as usize { ex.exclusion_bands.add(ex.rects[i]); }
            ex.indexed_edges=a.indexed as usize;
            if a.indexed==a.count {
                let [l,r]=ex.exclusion_bands.edges(unit(a.qy),unit(a.qb));
                t.edges(l,r);a=t.call();
                if a.next_request {
                    t.end(ex.exclusion_bands.next_bottom(unit(a.qy)));
                    a=t.call();
                }
            }
        }
        if a.ask_empty {t.empty(ctx,self.node);a=t.call();}
        let mut error=None;
        if a.ask_shift {
            match relative_offset(s.inset,f.child_percent_basis(),p.writing,ctx.tree.calc_table()) {
                Ok(v)=>{t.dx=v.x.raw();t.dy=v.y.raw();},
                Err(e)=>{error=Some(e);t.bad_shift=true;}
            }
            a=t.call();
        }
        if a.set_offer {self.space.available[0]=Available::Definite(unit(a.offer));}
        if a.set_inline {self.space.fixed[0]=Some((unit(a.fixed_inline),Definite(true)));}
        if a.set_block {self.space.fixed[1]=Some((unit(a.fixed_block),Definite(true)));}
        if a.get_ex {self.space.exclusions=f.exclusion_id(ctx);}
        if a.reset_ex {self.space.exclusions=None;}
        if a.share {
            self.space.clearance_floor=a.has_child_floor.then_some(unit(a.child_floor));
            self.space.margin_strut=strut(a.space_pos,a.space_neg);
        }
        if a.set_origin {self.space.bfc_offset=Some(pt(a.bx,a.by));}
        if a.place {
            let id=id.unwrap();
            f.place(ctx,id,pt(a.vx,a.vy));
            if a.scroll_request {
                let padding=f.metrics.padding;
                if let Some(scroll)=f.scroll_content_mut(){
                    let mut margins=self.m;
                    if a.scroll_trim {margins.top=Z;margins.bottom=Z;}
                    scroll.include_flow(pt(a.px,a.py),size,margins,padding,p.writing.reversed_physical_axes());
                }
            }
            if a.check_resume {
                f.independent=ctx.arena.with(id,|frag|super::resume::child_placed_ok(frag,s,self.m,unit(a.px),unit(a.inner),unit(a.start)));
            }
            if a.baseline {f.baseline(baselines.first,super::alignment_baseline(s.display,baselines),unit(a.vy));}
            if a.stage==5 {self.exports=ctx.arena.exclusions(ExclusionSpaceId(a.out_id)).rects.into_vec();}
        }
        a.update(f);
        *self=a.into_child(self.node,self.space.clone(),self.m,core::mem::take(&mut self.exports));
        match a.action {
            0=>FrameStep::Continue,
            1=>f.ask_intrinsic(ctx,self.node),
            2=>f.ask_box(ctx,self.node,self.space.clone()),
            3=>{f.phase=Phase::Children;FrameStep::Continue},
            4=>error.unwrap().into(),
            5=>panic!("float layout did not converge"),
            6=>panic!("resolved float placement"),
            _=>unreachable!(),
        }
    }
}
