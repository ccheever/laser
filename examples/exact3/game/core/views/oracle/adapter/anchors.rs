        static ISSUER: std::sync::Mutex<crate::kv::GcViewsIssuer> =
            std::sync::Mutex::new(crate::kv::GcViewsIssuer {last: 0});
        let mut revision=self.anchor_revision;
        let issued=crate::kv::gc_anchorkey_next(&mut ISSUER.lock().unwrap(), &mut revision).unwrap();
        assert!(issued, "anchor revision exhausted");
        let rect=crate::kv::GcRect{x:rect.x,y:rect.y,width:rect.width,height:rect.height};
        let split=name.len()>ANCHOR_BYTES;
        let mut rest=name;
        if self.anchors.is_empty() { self.anchors.push(AnchorPage::default()); }
        loop {
            let (part,tail)=rest.split_at(rest.floor_char_boundary(ANCHOR_BYTES));
            let page=self.anchors.last_mut().unwrap();
            let mut row=crate::kv::GcViewsAnchorRow::default();
            let used=page.state.used as usize;
            page.names.resize(used+part.len(),0);
            let result=crate::kv::gc_views_page_store(&mut page.state,&mut row,&mut page.names,
                part.as_bytes(),split,!tail.is_empty(),rect).unwrap();
            match result {
                0=>page.table.push(row),
                1=>{
                    page.names.truncate(used);
                    self.anchors.push(AnchorPage::default());
                    continue;
                },
                _=>unreachable!(),
            }
            if tail.is_empty() { break; }
            rest=tail;
        }
        self.anchor_revision=revision;
        self
