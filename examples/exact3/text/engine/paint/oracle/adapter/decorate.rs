        let remove=cell.is_soft_hyphen() && self.hyphen_end==Some(p.flow.byte(i+1)) &&
            hyphen::decoration_displaces(p,i,self.end,self.x-self.origin+slot.advance,self.available);
        if remove { self.hyphen_end=None; }
        let mut shown=None;
        if cell.is_soft_hyphen() {
            if let Some(h)=p.spaced_hyphens().get(self.ink.0.choice(0,paint_index(self.start),paint_index(self.end),paint_index(p.flow.cells.len()),paint_index(i),paint_index(self.b.byte())).unwrap() as usize){
                if h.end==self.end {
                    self.selection_extension=h.selection_extension(p,slot.text_item,self.x-self.origin,self.available);
                }
                if h.shows(self.x-self.origin+(p.prefix[h.end]-p.prefix[i]),self.available){
                    self.hyphen_end=Some(p.flow.byte(i+1));
                    shown=Some(h);
                }
            }
        }
        let bank=&mut self.ink.0;
        slot.advance=f64::from_bits(bank.decorate(0,paint_index(self.cursor),paint_index(p.flow.source_end(i)),
            remove,shown.is_some(),slot.advance.to_bits(),shown.as_ref().map_or(0,|h|h.width.to_bits())).unwrap());
        if let Some(h)=shown {
            let font=h.glyphs.font;
            for g in &h.glyphs.glyphs {
                assert!(bank.append(0,paint_index(self.cursor),g.id,g.cluster,g.advance.to_bits(),
                    g.x_offset.to_bits(),g.y_offset.to_bits(),font.0,font.size().to_bits(),true).unwrap());
            }
        }
