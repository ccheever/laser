        let remove=cell.is_soft_hyphen() && self.hyphen_end==Some(p.flow.byte(i+1)) &&
            hyphen::decoration_displaces(p,i,self.end,self.x-self.origin+slot.advance,self.available);
        if remove { self.hyphen_end=None; }
        let mut shown=None;
        if cell.is_soft_hyphen() && self.b.kind==BreakKind::Soft {
            if let Some(h)=p.spaced_hyphen(self.start,self.end).filter(|h|h.cell==i){
                if h.end==self.end {
                    self.selection_extension=h.selection_extension(p,slot.text_item,self.x-self.origin,self.available);
                }
                if h.shows(self.x-self.origin+(p.prefix[h.end]-p.prefix[i]),self.available){
                    self.hyphen_end=Some(p.flow.byte(i+1));
                    shown=Some(h);
                }
            }
        }
        let bank=self.ink.as_mut().unwrap();
        slot.advance=f64::from_bits(bank.decorate(0,self.cursor as u32,p.flow.source_end(i) as u32,
            remove,shown.is_some(),slot.advance.to_bits(),shown.as_ref().map_or(0,|h|h.width.to_bits())).unwrap());
        if let Some(h)=shown {
            let font=h.glyphs.font;
            for g in &h.glyphs.glyphs {
                assert!(bank.append(0,self.cursor as u32,g.id,g.cluster,g.advance.to_bits(),
                    g.x_offset.to_bits(),g.y_offset.to_bits(),font.0,font.size().to_bits(),true).unwrap());
            }
        }
