impl Held {
    fn install(&mut self, r:&Revision, shot:Forest) {
        let entries:Vec<_>=self.scene.rows::<Entry>().values().map(|v|v.0).collect();
        let packed:Vec<_>=entries.iter().flat_map(|e| {
            #[cfg(exact_native)]
            let stack=e.presented_stack;
            #[cfg(not(exact_native))]
            let stack=0u32;
            [e.visit,e.node as u64 | (e.outlet as u64)<<32,e.order as u64 | (e.column as u64)<<32,
                e.modal_group as u64 | (e.presentation as u64)<<32,stack as u64]
        }).collect();
        #[cfg(exact_native)]
        let covers:Vec<_>=self.scene.rows::<exact_scene::Covered>().values().flat_map(|(v,_)| {
            let chrome=self.scene.parent(v.node).and_then(|parent|self.scene.row::<exact_scene::Chrome>(parent));
            let (header,bar)=chrome.map_or((0,u32::MAX),|(c,_)|(c.header,c.bar));
            [v.node,v.whole,header,bar]
        }).collect();
        #[cfg(not(exact_native))]
        let covers:Vec<u32>=vec![];
        let n=entries.len();
        let mut order=vec![0;n];
        let mut visible=vec![0;shot.children.len()];
        assert!(k::apple_snapshot_entries(&shot.rows,&packed,cfg!(exact_native),&covers,&mut order,
            &mut vec![0;n],&mut vec![0;n],&mut visible).unwrap());
        let mut state=self.state.get();
        let loan=k::AppleRevision{session:r.header.session,generation:r.header.generation.into(),
            revision:r.header.revision,handle:r as *const Revision as u64};
        assert!(k::apple_snapshot_install(&mut state,&loan,shot.rows.as_ptr() as u64,
            std::ptr::from_ref(&self.grid) as u64,r.header.roots,n as u32,k::apple_snapshot_modal(&shot.geom).unwrap()).unwrap());
        self.entries=order.iter().map(|i|entries[(*i/5) as usize]).collect();
        self.visible=visible;
        self.shot=shot;
        self.state.set(state);
        self.order_ready.set(false);
        self.all_ready.set(false);
    }
    fn ready(&self,live:bool,n:usize) {
        let mut state=self.state.get();
        k::apple_snapshot_cache(&mut state,live,n as u32).unwrap();
        self.state.set(state);
        self.order_ready.set(state.ready&1!=0);
        self.all_ready.set(state.ready&2!=0);
    }
}
