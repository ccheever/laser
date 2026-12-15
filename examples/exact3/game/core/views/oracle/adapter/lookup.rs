        let t=&self.view.anchors;
        let names=&self.view.anchor_names;
        let offset=crate::kv::gc_views_anchor_find(t,names,(t.len()/6).try_into().unwrap(),
            names.len().try_into().unwrap(),name.as_bytes()).unwrap();
        if offset==u32::MAX{return None;}
        let f=|i:usize|f32::from_bits(t[offset as usize+i]);
        Some(Rect{x:f(2),y:f(3),width:f(4),height:f(5)})
