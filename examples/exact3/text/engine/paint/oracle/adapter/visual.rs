        let leading = self.leading_end < self.fit_end && self.break_spaces_text;
        let count = if leading {
            (self.first..self.leading_end).filter(|&i|self.justifiable_space(p,i)).count()
        } else { 0 };
        let v=engine_k::te_paint_visual(self.origin,self.used,self.x,self.available,base.into(),
            p.styles[0].text_align as u32,self.b.kind as u32,self.spaces as u32,
            self.break_spaces_text,if leading {self.leading_width}else{0.},count as u32).unwrap();
        self.content_fits=v.fits!=0;
        self.used=v.used;
        self.share=v.share;
        self.x=v.x;
        self.pen_gap=v.gap;
        self.aligned=v.aligned;
        self.justification_edges=(v.snap!=0).then_some([v.edge1,v.edge2]);
