        let count=self.anchors.len()/6;
        let used=self.anchor_names.len();
        self.anchors.resize(self.anchors.len()+6,0);
        self.anchor_names.resize(used+name.len(),0);
        let rc=crate::kv::gc_views_anchor_store(&mut self.anchors,&mut self.anchor_names,
            count.try_into().unwrap(),used.try_into().unwrap(),name.as_bytes(),
            rect.x,rect.y,rect.width,rect.height).unwrap();
        assert_eq!(rc,0);
        self.anchor_revision=Some(AnchorRevision(std::sync::Arc::new(())));
        self
