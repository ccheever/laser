        let caps = shaper.capabilities();
        let mut view=LineBatch::new().0;
        for (i,cell) in self.flow.cells.iter().enumerate() {
            let src=self.flow.source(i);
            let style=self.flow.style(i);
            let hang=whitespace::phase_two(self.styles[style].white_space)==whitespace::Trailing::Hang;
            assert!(view.cell(0,selection_index(cell.byte()),selection_index(self.flow.byte(i+1)),
                cell.selection_bits(),selection_index(src.start),selection_index(src.end),selection_index(style),hang).unwrap());
        }
        for (i,c) in self.runs.iter().enumerate() {
            let bytes=&c.run.bytes;
            assert!(view.cache_run(0,selection_index(bytes.start),selection_index(bytes.end),selection_index(i)).unwrap());
        }
        let mut width = 0.;
        let mut start = 0;
        for &raw in &self.breaks {
            let Some(b) = self.filter_break(raw,self.filter) else { continue; };
            let mut id=[0];
            let end=view.locate(0,b.byte() as u64,&mut id).unwrap() as usize;
            let style = &self.styles[id[0] as usize];
            let action = engine_k::te_intrinsic_step(b.kind as u32,min,
                style.overflow_wrap==OverflowWrap::Anywhere,style.word_break==WordBreak::BreakWord,
                self.allowed(&b),!self.tabs().is_empty(),!self.edge_prefix().is_empty(),
                !self.spaced_hyphens().is_empty(),self.flow.has_place,self.flow.has_paint_positions,
                !self.itemization.boxes.is_empty()).unwrap();
            if action==0 { continue; }
            let indent = engine_k::te_selection_indent(selection_index(start),self.settings.indent.raw()).unwrap();
            let cached = if action==1 { self.try_intrinsic_segment(start,end,&mut view,indent,caps) } else { None };
            let (used,line) = match cached {
                Some(used) => (used,None),
                None => {
                    let (line,used) = self.paint(start,b,LayoutUnit::ZERO,indent,0.,shaper);
                    (used,Some(line))
                }
            };
            let request = engine_k::te_intrinsic_used(used,min,line.is_some(),
                line.as_ref().map_or(0,|l|l.used.raw())).unwrap();
            if request.minimum==2 { panic!("defined layout length: NanInput"); }
            let contribution = if request.minimum==0 { used }
                else if let Some(line) = line { self.minimum_line_width(&line).to_f64() }
                else { self.minimum_segment_width(start,end,LayoutUnit::from_raw(request.raw)).to_f64() };
            width=engine_k::te_intrinsic_grow(width,indent,contribution,cfg!(target_arch="aarch64")).unwrap();
            start=end;
        }
        unit(width,Rounding::Ceil)
