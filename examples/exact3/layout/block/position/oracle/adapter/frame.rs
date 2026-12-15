fn dispatch(input:&[u32])->Reply {
    let mut answer=[0;32];
    let data=input.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
    assert!(lb_native::lb_position_call(&data,&mut answer).unwrap());
    answer
}
fn unit(x:u32)->U{U::from_raw(x as i32)}
fn rect(v:&[u32])->LayoutRect{LayoutRect{x:unit(v[0]),y:unit(v[1]),width:unit(v[2]),height:unit(v[3])}}
fn edges(v:&[u32])->LayoutSides{LayoutSides{top:unit(v[0]),right:unit(v[1]),bottom:unit(v[2]),left:unit(v[3])}}
fn unpack_cb(v:&[u32])->PositioningContainer{
    use WritingMode::*;
    let mode=[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr][v[4] as usize];
    let direction=[Direction::Ltr,Direction::Rtl][v[5] as usize];
    PositioningContainer{padding_box:rect(v),writing:Writing{mode,direction}}
}
impl MeasuredBlockFrame {
    pub(super) fn place_positioned(&mut self,ctx:&StepContext<'_>,id:FragmentId,offset:LayoutPoint){
        if dispatch(&vertical_args(ctx,None))[0]==0{return self.place(ctx,id,offset);}
        self.children.extend([(ctx.arena,PlacedChild{fragment:id,offset})]);
        if ctx.arena.with(id,|f|!f.out_of_flow.is_empty()) {
            let f=ctx.arena.get(id);
            for &e in f.out_of_flow.iter(){
                let v=dispatch(&vertical_args(ctx,Some((e,&f,offset))));
                let mut out=e;
                out.static_position=LayoutPoint{x:unit(v[8]),y:unit(v[9])};
                out.containing_block=(v[7]!=0).then(||unpack_cb(&v[1..]));
                self.extras().pending_oof.push_back(out);
            }
        }
    }
    pub(super) fn position_step(&mut self,ctx:&StepContext<'_>)->FrameStep{
        let v=dispatch(&position_args(self,ctx));
        match v[0]{
            0=>{self.phase=Phase::Publish;return FrameStep::Continue;}
            1=>{let ex=self.extras();let e=ex.pending_oof.pop_front().unwrap();ex.exported.push(e);return FrameStep::Continue;}
            2=>{
                let e=self.extras().pending_oof.pop_front().unwrap();
                let c=unpack_cb(&v[1..]);
                #[cfg(debug_assertions)]
                let e=self.seeded_static_entry(e,if v[11]!=0{e.containing_block.unwrap()}else{c});
                let child=ctx.tree.style(e.node);
                let position=match PositionedBox::new_with_clearance(e,solver(child),c,edges(&v[7..]),self.space.env,ctx.tree){
                    Ok(b)=>b,Err(error)=>return error.into()
                };
                #[cfg(debug_assertions)]
                let position=if v[12]!=0{position.resolving_in_the_exporter()}else{position};
                self.extras().position=Some(Box::new(position));
            }
            3=>{},
            _=>unreachable!()
        }
        match self.extras().position.as_mut().unwrap().step(ctx){
            PositionedStep::Ask(q)=>FrameStep::Ask(q),
            PositionedStep::Place(id,offset)=>{
                self.extras().position=None;
                self.place_positioned(ctx,id,offset);
                FrameStep::Continue
            }
        }
    }
    pub(super) fn publish(&mut self,ctx:&StepContext<'_>,budget:&mut Budget)->FrameStep{
        let style=ctx.tree.style(ctx.node);
        let mut input=publish_args(self,style);
        let mut v=dispatch(&input);
        if v[0]==1{
            return FrameStep::Finish(FrameAnswer::Intrinsic(self.metrics.inline_contribution_for(style,&self.space,ctx.tree.calc_table(),self.intrinsics)));
        }
        let mut lines=None;
        if v[28]!=0 {
            lines=self.lines.as_mut().unwrap().publish(ctx.arena,budget);
            input[25]=lines.is_some() as u32;
            v=dispatch(&input);
            if v[0]==2{return FrameStep::Continue;}
            self.lines=None;
        }
        let size=LayoutSize{width:unit(v[1]),height:unit(v[2])};
        let exclusions_out=if v[6]!=0{self.exclusion_id(ctx)}else{None};
        let (overflow,scroll)=if v[7]!=0{
            logical::rebuild_vertical_overflow_and_scroll(style.writing,style,size,&self.children,ctx.arena,ctx.tree)
        }else if v[8]!=0{
            self.include_overflow(LayoutRect{width:size.width,height:size.height,..Default::default()},LayoutPoint::default());
            (self.overflow,None)
        }else{
            let scroll=(v[13]!=0).then(||Box::new(ScrollGeometry{port:rect(&v[14..]),overflow:rect(&v[18..])}));
            (rect(&v[9..]),scroll)
        };
        let exported=self.extras.as_deref_mut().map_or_else(Vec::new,|e|core::mem::take(&mut e.exported));
        let id=ctx.arena.insert(Fragment{node:ctx.node,key:ctx.key.unwrap(),size,lines,children:core::mem::take(&mut self.children),
            padding:self.metrics.padding,border:edges(&v[22..]),baselines:self.baselines,overflow,scroll,bfc_block_offset:Some(unit(v[26])),
            self_collapsing:v[3]!=0,end_margin_strut:MarginStrut{positive:unit(v[4]),negative:unit(v[5])},exclusions_out,out_of_flow:exported.into(),
            proof:[HeightProof::Definite,HeightProof::Measured,HeightProof::Unproved][v[27] as usize],provisional:ctx.provisional,..Default::default()});
        if v[29]!=0{ctx.arena.release_lines(lines.unwrap());}
        match v[0]{
            3=>{self.extras().root=Some(id);self.phase=Phase::Release;FrameStep::Continue}
            4=>FrameStep::Finish(FrameAnswer::Layout(id)),
            _=>unreachable!()
        }
    }
}
