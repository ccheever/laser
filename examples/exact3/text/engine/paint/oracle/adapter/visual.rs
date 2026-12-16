        let w=&self.width;
        let leading=w.leading_end<paint_index(self.fit_end) && w.breaks!=0;
        let count=if leading {w.leading_count}else{0};
        let v=engine_k::te_paint_visual(cfg!(target_arch="aarch64"), self.origin,self.used,self.x,self.available,base.into(),
            p.styles[0].text_align as u32,self.b.kind as u32,w.spaces,
            w.breaks!=0,if leading {w.leading_width}else{0.},count).unwrap();
        self.content_fits=v.fits!=0;
        self.used=v.used;
        self.share=v.share;
        self.x=v.x;
        self.pen_gap=v.gap;
        self.aligned=v.aligned;
        self.justification_edges=(v.snap!=0).then_some([v.edge1,v.edge2]);
