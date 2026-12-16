        let same = self.break_spaces_text && i>self.first && i<self.fit_end && i!=self.leading_end
            && fast::lower(p,p.flow.byte(i))==fast::lower(p,p.flow.byte(i-1));
        let ew=p.edge_width_at(i);
        if cell.is_tab() && (self.first..self.ink_end).contains(&i){
            let tabs=p.tabs();
            let t=tabs.binary_search_by_key(&i,|p|p.0).unwrap();
            slot.advance=tabs[t].1.advance(self.x+self.tab_offset+ew.0);
        }
        let mut w=k::TePaintWidth{
            x:self.x,used:self.used,leading_width:self.leading_width,excess:self.fit_excess,
            leading_end:self.leading_end as u32,spaces:self.spaces as u32,
            prefix_start:self.prefix_spaces.start as u32,prefix_end:self.prefix_spaces.end as u32,
            text_start:self.text_ends.map_or(u32::MAX,|t|t.0 as u32),
            text_end:self.text_ends.map_or(u32::MAX,|t|t.1 as u32),
            breaks:self.break_spaces_text as u32,..Default::default()
        };
        assert!(k::te_paint_width(&mut w,cell.end_slot(i as u32),self.first as u32,self.fit_end as u32,
            self.skipped_space as u32,p.styles[cell_style].white_space as u32,self.b.kind as u32,
            p.settings.applies(PlaceRule::LeadingSpaceRun),i>0 && p.flow.style(i-1)==cell_style,same,
            !p.itemization.boxes.is_empty(),slot.advance,ew.0,ew.1,self.origin,self.available).unwrap());
        slot.advance=w.advance;
        slot.fits_line=w.fits!=0;
        self.x=w.x;
        self.used=w.used;
        self.leading_width=w.leading_width;
        self.fit_excess=w.excess;
        self.leading_end=w.leading_end as usize;
        self.spaces=w.spaces as usize;
        self.prefix_spaces=w.prefix_start as usize..w.prefix_end as usize;
        self.text_ends=(w.text_start!=u32::MAX).then_some((w.text_start as usize,w.text_end as usize));
        self.break_spaces_text=w.breaks!=0;
    }
