    fn step(&mut self,p:PreparedRef<'_>, shaper:&mut dyn Shaper)->Poll<bool>{
        #[cfg(test)] {
            // The original test deliberately restores an earlier observation.
            if matches!(self.phase,Phase::ObserveBox{..}) { self.machine.phase=10; }
            if matches!(self.machine.phase,9|10|11|13|14){self.piece_steps+=1;}
        }
        let mut index=0;
        let reply=match self.machine.phase {
            0=>{
                let trim=self.ink_end>self.fit_end && {
                    let i=self.ink_end-1;
                    k::te_paint_trim_ink(p.flow.cells[i].end_slot(paint_index(i)),p.styles[p.flow.style(i)].white_space as u32,
                        p.settings.applies(PlaceRule::TrailingTrim)).unwrap()
                };
                if trim {self.ink_end-=1;}
                trim as u32
            }
            1=>{
                let i=self.start+self.machine.cursor as usize;
                if i==self.end {0} else {
                    self.ink.project(p,self.start,i);
                    let item=k::te_paint_slot(&mut self.slot_state,p.flow.cells[i].end_slot(paint_index(i)),
                        paint_index(p.flow.style(i)),paint_optional(p.itemization.context(i)),
                        has_text_range(&p.flow,i,p.settings)).unwrap();
                    assert!(self.ink.0.open(0,paint_index(self.slots.len())).unwrap());
                    self.slots.push(Slot{text_item:item as usize,..Default::default()});
                    1
                }
            }
            2=>{
                let code=self.start_run(p,shaper);
                index=paint_index(self.cluster_end);
                code
            }
            3=>{
                let Phase::Shape(shape)=&mut self.phase else{unreachable!()};
                let reply=shape.step(shaper,&p.flow.text,self.synchronous);
                if reply.0.is_ready(){assert!(self.ink.0.shape(0,paint_index(self.run),true).unwrap());}
                match reply{
                    (Poll::Pending,yielded)=>yielded as u32,
                    (Poll::Ready(Ok(run)),_)=>{self.phase=Phase::Glyphs(Glyphs::Shaped(run),0);2}
                    (Poll::Ready(Err(e)),_)=>{self.shape_failure=Some(e);3}
                }
            }
            4=>{
                let Phase::Glyphs(source,offset)=&mut self.phase else{unreachable!()};
                let (font,glyphs)=source.parts(&p.runs[self.run]);
                if let Some(g)=glyphs.get(*offset) {
                    let i=self.start+self.ink.0.locate(0,g.cluster-paint_index(p.flow.byte(self.start))).unwrap() as usize;
                    assert!(self.ink.0.append(0,paint_index(i-self.start),
                        g.id,g.cluster,g.advance.to_bits(),g.x_offset.to_bits(),g.y_offset.to_bits(),
                        font.0,font.size().to_bits(),false).unwrap());
                    *offset+=1;
                    1
                } else {0}
            }
            5=>{index=paint_index(self.run_start);0}
            6=>{
                let a=self.alignment.as_mut().unwrap();
                let done=a.step(p,self.start,&mut self.slots);
                if done {
                    let e=a.extent();
                    self.ascent=e.above;
                    self.descent=e.below;
                }
                done as u32
            }
            7=>{
                if self.cursor<self.slots.len(){self.place_width(p);}
                0
            }
            8=>{
                let Phase::Visual(order)=&mut self.phase else{unreachable!()};
                if order.step(&p.bidi) {
                    self.order=core::mem::take(&mut order.result.order);
                    if p.itemization.boxes.is_empty(){1}else{
                        self.order_levels=core::mem::take(&mut order.result.levels);
                        2
                    }
                } else {0}
            }
            9=>{
                if let Some(&cell)=self.order.get(self.visual_cursor){
                    if let Some(index)=p.itemization.context(cell){
                        self.phase=Phase::ObserveBox{cell,index};
                        2
                    } else {1}
                } else {0}
            }
            10=>{
                let Phase::ObserveBox{cell,index}=self.phase else{unreachable!()};
                let b=&p.itemization.boxes[index];
                let flags=k::te_paint_observe(p.flow.cells[cell].end_slot(paint_index(cell)),paint_index(self.first),paint_index(self.ink_end),
                    paint_index(self.start),paint_index(b.cells.start),paint_index(b.cells.end),b.culled,b.edges[1].advance()).unwrap();
                if flags&2!=0 {self.slots[cell-self.start].opening_box=Some(index);}
                self.pieces.observe(p,index,cell,self.start..self.end,flags&1!=0);
                if let Some(parent)=b.parent{self.phase=Phase::ObserveBox{cell,index:parent};1}else{0}
            }
            11=>{
                if let Some(edges)=self.pieces.attachment(self.visual_cursor){
                    for (side,(cell,advance)) in edges.into_iter().enumerate(){
                        self.slots[cell-self.start].visual_edges[side]+=advance;
                    }
                    1
                }else{0}
            }
            12=>{
                if let Some(&i)=self.order.get(self.visual_cursor){
                    self.visual_cursor+=1;
                    self.start_emit(p,i);
                    match self.phase{Phase::EmitBox{..}=>2,Phase::EmitGlyphs{..}=>3,_=>1}
                }else{0}
            }
            13=>{
                self.emit_box_payload(p);
                match self.phase{Phase::EmitBox{..}=>1,Phase::EmitGlyphs{..}=>2,_=>0}
            }
            14=>{
                if let Some(piece)=self.pieces.next(&p.itemization.boxes,&self.atomics){
                    assert!(self.ink.0.place(0,2,paint_index(self.placed_pieces.len()),0,0,piece.inline.raw(),piece.baseline.raw()).unwrap());
                    self.placed_pieces.push(piece);1
                }else{0}
            }
            15=>self.slots.pop().is_some()as u32,
            16=>{
                let Phase::EmitGlyphs{bank_index,source,baseline,inline,font,expansion,range_end}=&mut self.phase else{unreachable!()};
                let mut raw=[0u32;5];
                let code=self.ink.0.pop(0,*bank_index,&mut raw).unwrap();
                assert!(code<=2);
                if code!=0 {
                    let mut glyph=Glyph{id:raw[0],advance:f32::from_bits(raw[1]),x_offset:f32::from_bits(raw[2]),
                        y_offset:f32::from_bits(raw[3]),cluster:raw[4]};
                    let v=k::te_paint_glyph(*inline,glyph.advance,*expansion,range_end.unwrap_or_default(),
                        range_end.is_some(),code==2).unwrap();
                    glyph.advance=v.advance;
                    assert!(self.ink.0.place(0,0,paint_index(self.glyphs.len()),paint_index(source.start),paint_index(source.end),v.origin,baseline.raw()).unwrap());
                    self.glyphs.push(PlacedGlyph{glyph,source:source.clone(),font:*font,inline:LayoutUnit::from_raw(v.origin),baseline:*baseline});
                    *inline=v.next;
                    1
                } else {
                    let last=self.glyphs.last().expect("emitted glyph");
                    self.pen_gap=self.x-last.inline.to_f64()-f64::from(last.glyph.advance);
                    0
                }
            }
            _=>unreachable!()
        };
        let previous=self.machine.phase;
        let phase=k::te_paint_step(&mut self.machine,reply,index).unwrap();
        if phase==18{return Poll::Pending}
        if phase==17{return Poll::Ready(true)}
        if (9..=14).contains(&phase) {self.visual_cursor=self.machine.cursor as usize;}
        self.cursor=self.machine.cursor as usize;
        if previous==5 && phase==5 {self.place_metrics(p);}
        if previous==5 && phase==2 || previous==2 && reply==2 {self.run+=1;}
        if previous!=phase {
            match phase{
                1=>{
                    for h in p.spaced_hyphens(){
                        assert!(self.ink.0.hyphen(0,paint_index(h.cell),paint_index(h.end),h.width.to_bits(),h.following as u32).unwrap());
                    }
                    self.slots.reserve_exact(self.end-self.start);
                    self.glyphs.reserve(self.end-self.start);
                    self.phase=Phase::Slots;
                }
                2=>{
                    if previous==1 {
                        self.text_ranges.reserve_exact(self.slot_state.ranges as usize);
                        self.has_empty_inline=self.slot_state.empty!=0;
                        self.has_line_content=self.slot_state.content!=0;
                    }
                    self.phase=Phase::Run;
                }
                5=>self.phase=Phase::Metrics,
                6=>{
                    self.alignment=Some(Alignment::new(p,self.start..self.end));
                    self.phase=Phase::Align;
                }
                7=>self.phase=Phase::Width,
                8=>self.start_visual(p),
                9=>self.phase=Phase::Observe,
                11=>self.phase=Phase::Attach,
                12=>self.phase=Phase::Emit,
                14=>self.phase=Phase::EmitPieces,
                15=>self.phase=Phase::Cleanup,
                3|4|10|13|16=>(),
                _=>unreachable!(),
            }
        }
        Poll::Ready(false)
    }

    fn start_run(&mut self,p:PreparedRef<'_>,shaper:&mut dyn Shaper)->u32 {
        let first=p.flow.byte(self.first);
        let last=p.flow.byte(self.ink_end);
        let Some(cache)=p.runs.get(self.run).filter(|r|r.run.bytes.start<last) else{
            return self.needs_alignment as u32;
        };
        let r=&cache.run;
        let seg=k::te_paint_run(paint_index(r.bytes.start),paint_index(r.bytes.end),paint_index(first),paint_index(last)).unwrap();
        if seg.valid==0{return 2}
        let origin=paint_index(p.flow.byte(self.start));
        self.run_start=self.start+self.ink.0.locate(0,seg.start-origin).unwrap() as usize;
        self.cluster_end=self.start+self.ink.0.locate(0,seg.end-origin).unwrap() as usize;
        let stop=k::te_paint_shape(p.flow.cells[self.run_start].end_slot(paint_index(self.run_start)),
            paint_index(self.cluster_end),seg.start,seg.end,paint_index(self.hyphen_end.unwrap_or_default())).unwrap();
        if stop==0{return 3}
        let a=self.run_start;
        let z=self.start+self.ink.0.locate(0,stop-origin).unwrap() as usize;
        let flags=k::te_paint_edges(seg.start,stop,paint_index(r.bytes.start),paint_index(r.bytes.end),
            fast::cp(p,a.wrapping_sub(1)),fast::cp(p,a),fast::cp(p,z-1),fast::cp(p,z),
            shaping::joining_run(r),self.hyphen_end==Some(stop as usize)).unwrap();
        if let Some(idx)=fast::cached(&mut self.ink,p,self.run,seg.start,stop,flags,shaper.capabilities()){
            self.phase=Phase::Glyphs(Glyphs::Cached(idx),0);
            return 4;
        }
        match cache.line_source(&p.styles[r.style],seg.start as usize..stop as usize,p.settings.joining,fast::edges(flags),shaper.capabilities()){
            LineSource::Cached(_)=>unreachable!("cache decision differs"),
            LineSource::Shape(shape)=>{assert!(self.ink.0.shape(0,paint_index(self.run),false).unwrap());self.phase=Phase::Shape(shape);5}
        }
    }

    fn place_metrics(&mut self,p:PreparedRef<'_>){
        let i=self.cursor;
        let c=p.flow.cells[i];
        let slot=&mut self.slots[i-self.start];
        let mut metrics=[0u64;2];
        let end=self.cluster_end.checked_sub(1).map_or(0,|at|paint_index(p.flow.source_end(at)));
        assert!(self.ink.0.measure(0,paint_index(i-self.start),end,&mut metrics).unwrap());
        let row=self.ink.row(i-self.start);
        let style=&p.styles[row[4] as usize];
        let font=p.run_metrics(self.run);
        let e=extents(font,style);
        let mut a=(0,0,0,style.vertical_align);
        if c.is_atomic(){
            let b=p.flow.atomic(i).unwrap();
            a=(b.width.raw(),b.height.raw(),b.baseline.raw(),b.vertical_align);
        }
        let m=k::te_paint_measure(cfg!(target_arch="aarch64"), c.end_slot(paint_index(i)),metrics[1]!=0,row[2]!=row[3],
            paint_index(self.cluster_end),f64::from_bits(metrics[0]),self.ascent,self.descent,e.above,e.below,style.letter_spacing.raw(),style.word_spacing.raw(),a.0,a.1,a.2).unwrap();
        self.cluster_end=m.cluster_end as usize;
        self.has_line_content|=m.content!=0;
        slot.advance=m.advance;
        slot.extent=Extent{above:m.above,below:m.below};
        slot.line_height=height(font,style);
        slot.align=a.3;
        slot.measured=true;
        self.needs_alignment|=a.3!=VerticalAlign::Baseline;
        self.ascent=m.ascent;
        self.descent=m.descent;
    }
