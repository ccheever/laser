        let caps = shaper.capabilities();
        let mut width = 0.;
        let mut start = 0;
        for &raw in &self.breaks {
            let Some(b) = self.filter_break(raw,self.filter) else { continue; };
            let end = self.flow.index(b.byte());
            let style = &self.styles[self.flow.style(end-1)];
            let action = engine_k::te_intrinsic_step(b.kind as u32,min,
                style.overflow_wrap==OverflowWrap::Anywhere,style.word_break==WordBreak::BreakWord,
                self.allowed(&b),!self.tabs().is_empty(),!self.edge_prefix().is_empty(),
                !self.spaced_hyphens().is_empty(),self.flow.has_place,self.flow.has_paint_positions,
                !self.itemization.boxes.is_empty()).unwrap();
            if action==0 { continue; }
            let indent = engine_k::te_selection_indent(start as u32,self.settings.indent.raw()).unwrap();
            let cached = if action==1 { self.try_intrinsic_segment(start,end,b,indent,caps) } else { None };
            let (used,line) = match cached {
                Some(used) => (used,None),
                None => {
                    let (line,used) = self.paint(start,b,LayoutUnit::ZERO,indent,0.,shaper);
                    (used,Some(line))
                }
            };
            let request = engine_k::te_intrinsic_used(used,min,line.is_some(),
                line.as_ref().map_or(0,|l|l.used.raw())).unwrap();
            let contribution = if request.minimum==0 { used }
                else if let Some(line) = line { self.minimum_line_width(&line).to_f64() }
                else { self.minimum_segment_width(start,end,LayoutUnit::from_raw(request.raw)).to_f64() };
            width=engine_k::te_intrinsic_grow(width,indent,contribution).unwrap();
            start=end;
        }
        unit(width,Rounding::Ceil)
