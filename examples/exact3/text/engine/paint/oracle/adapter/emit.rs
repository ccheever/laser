        let cell=p.flow.cells[i];
        let ew=p.edge_width_at(i);
        let range=has_text_range(&p.flow,i,p.settings);
        let a=cell.is_atomic().then(||p.flow.atomic(i).unwrap());
        let extra=self.selection_extension.as_ref()
            .filter(|(extent,_)|p.flow.source_end(i)==extent.source.end && cell.is_text())
            .map_or(0.,|(extent,_)|extent.advance.to_f64());
        let [lo,hi]=self.hanging.unwrap_or_default();
        let v=k::te_paint_emit(cfg!(target_arch="aarch64"), cell.end_slot(paint_index(i)),paint_index(self.fit_end),paint_index(self.ink_end),
            p.settings.applies(PlaceRule::TabRange),range,self.ink.0.present(0,paint_index(i-self.start)).unwrap(),offset,self.x,
            slot.visual_edges[0],slot.visual_edges[1],slot.advance,expansion,ew.0,ew.1,
            range_end.unwrap_or_default(),range_end.is_some(),self.pen_gap,extra,
            a.as_ref().map_or(0,|b|b.baseline.raw()),self.hanging.is_some(),lo,hi).unwrap();
        let baseline=LayoutUnit::from_raw(v.baseline);
        let inline=v.origin;
        let left=LayoutUnit::from_raw(v.inline_pos);
        if let Some(a)=a{
            let src=p.flow.source(i);
            assert!(self.ink.0.place(0,1,paint_index(self.atomics.len()),paint_index(src.start),paint_index(src.end),v.inline_pos,v.top).unwrap());
            self.atomics.push(k::TePlacedAtomic{node_index:a.node.index,node_generation:a.node.generation,
                source_start:paint_index(src.start),source_end:paint_index(src.end),inline_pos:v.inline_pos,
                top:v.top,width:a.width.raw(),height:a.height.raw()});
        }
        self.hanging=(v.hang!=0).then_some([v.lo,v.hi]);
        if range{
            let src=p.flow.source(i);
            assert!(self.ink.0.place(0,3,paint_index(self.text_ranges.len()),paint_index(src.start),paint_index(src.end),v.inline_pos,v.baseline).unwrap());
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
