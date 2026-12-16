        let cell=p.flow.cells[i];
        let ew=p.edge_width_at(i);
        let range=has_text_range(&p.flow,i,p.settings);
        let a=cell.is_atomic().then(||p.flow.atomic(i).unwrap());
        let extra=self.selection_extension.as_ref()
            .filter(|(extent,_)|p.flow.source_end(i)==extent.source.end && cell.is_text())
            .map_or(0.,|(extent,_)|extent.advance.to_f64());
        let [lo,hi]=self.hanging.unwrap_or_default();
        let v=k::te_paint_emit(cfg!(target_arch="aarch64"), cell.end_slot(i as u32),self.fit_end as u32,self.ink_end as u32,
            p.settings.applies(PlaceRule::TabRange),range,self.ink.0.present(0,(i-self.start) as u32).unwrap(),offset,self.x,
            slot.visual_edges[0],slot.visual_edges[1],slot.advance,expansion,ew.0,ew.1,
            range_end.unwrap_or_default(),range_end.is_some(),self.pen_gap,extra,
            a.as_ref().map_or(0,|b|b.baseline.raw()),self.hanging.is_some(),lo,hi).unwrap();
        let baseline=LayoutUnit::from_raw(v.baseline);
        let inline=v.origin;
        let left=LayoutUnit::from_raw(v.inline_pos);
        if let Some(a)=a{
            let src=p.flow.source(i);
            assert!(self.ink.0.place(0,1,self.atomics.len() as u32,src.start as u32,src.end as u32,v.inline_pos,v.top).unwrap());
            self.atomics.push(k::TePlacedAtomic{node_index:a.node.index,node_generation:a.node.generation,
                source_start:src.start as u32,source_end:src.end as u32,inline_pos:v.inline_pos,
                top:v.top,width:a.width.raw(),height:a.height.raw()});
        }
        self.hanging=(v.hang!=0).then_some([v.lo,v.hi]);
        if range{
            let src=p.flow.source(i);
            assert!(self.ink.0.place(0,3,self.text_ranges.len() as u32,src.start as u32,src.end as u32,v.inline_pos,v.baseline).unwrap());
            self.text_ranges.push(PlacedTextRange{
                byte:cell.byte(),glyphs_before:self.glyphs.len(),
                gap:LayoutUnit::from_raw(v.gap),advance:LayoutUnit::from_raw(v.advance),
                range:LineTextRange{character:cell.ch(),source:p.flow.source(i),
                    position:LayoutPoint{x:left,y:baseline},width:LayoutUnit::from_raw(v.width)}
            });
        }
        self.pen_gap=v.pen;
        self.x=v.x;
        if let Some(index)=p.itemization.context(i){
            let bounds=[v.left,v.right];
