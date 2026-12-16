        let same = self.width.breaks!=0 && i>self.first && i<self.fit_end && i!=self.width.leading_end as usize
            && fast::lower(p,p.flow.byte(i))==fast::lower(p,p.flow.byte(i-1));
        let ew=p.edge_width_at(i);
        if cell.is_tab() && (self.first..self.ink_end).contains(&i){
            let tabs=p.tabs();
            let t=tabs.binary_search_by_key(&i,|p|p.0).unwrap();
            slot.advance=tabs[t].1.advance(self.x+self.tab_offset+ew.0);
        }
        let w=&mut self.width;
        assert!(k::te_paint_width(w,cell.end_slot(paint_index(i)),paint_index(self.first),paint_index(self.fit_end),
            paint_index(self.skipped_space),p.styles[cell_style].white_space as u32,self.b.kind as u32,
            p.settings.applies(PlaceRule::LeadingSpaceRun),i>0 && p.flow.style(i-1)==cell_style,same,
            !p.itemization.boxes.is_empty(),slot.advance,ew.0,ew.1,self.origin,self.available).unwrap());
        slot.advance=w.advance;
        slot.fits_line=w.fits!=0;
        self.x=w.x;
        self.used=w.used;
    }
