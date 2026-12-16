        use inspect_k as k;
        let seeds = options.include_raw_epoch_seed as u32
            | (options.omit_stamp_relation_seed as u32) << 1
            | (options.omit_first_slot_seed as u32) << 2
            | (options.omit_cached_resources_seed as u32) << 3
            | (options.force_opaque_seed as u32) << 4
            | (options.quadratic_rescan_seed as u32) << 5;
        let vp = self.current_viewport();
        let env = self.window.layout_env();
        let (mut fragment,mut opaque,mut boundary_violations)=(Vec::new(),Vec::new(),Vec::new());
        let mut work=k::ce_inspect_work_start().unwrap() as usize;
        let request=k::ce_inspect_plan_options(seeds,self.session.is_some()).unwrap();
        if request!=0 {
            self.session.as_ref().unwrap().canonical_encode(&self.view.sites.roots,
                exact_core_plan::CanonicalPlanOptions {
                    include_raw_epoch_seed: request&1!=0,
                    omit_first_slot_seed: request&2!=0,
                    omit_cached_resources_seed: request&4!=0,
                    force_opaque_seed: request&8!=0,
                    quadratic_rescan_seed: request&16!=0,
                }, &mut fragment,&mut opaque,&mut boundary_violations,&mut work);
        }
        #[cfg(not(exact_native))]
        let (acked,flight,stamp)=self.view.scene.canonical_stamp();
        #[cfg(exact_native)]
        let (acked,flight,stamp)=(false,false,false);
        // K writes the engine frame and lays out the whole image. The URL and
        // the plan fragment stay in their owners; K copies every part. No loan
        // passed to K exceeds one slice, so no image Rust can build is refused.
        let mut frame=[0u8;75];
        let mut result=[0;3];
        let mut parts=[k::CeInspectPart::default();5];
        let status=k::ce_canonical(seeds,vp.width.to_bits(),vp.height.to_bits(),vp.font.to_bits(),
            self.url.len() as u64,env.fold.posture,env.fold.cols,env.fold.rows,env.fold.separating,
            env.regions.present,env.keyboard_height.to_bits(),self.window.rooted,
            self.window.back_to_first_tab,self.session.is_some(),fragment.len() as u64,work as u64,
            self.view.generation,self.next_turn_index(),cfg!(exact_native),acked,flight,stamp,
            self.queue.len() as u64,self.window.intents.len() as u64,
            self.window.surface_messages.len() as u64,isize::MAX as u64,&mut frame,&mut result,&mut parts);
        match status {
            Ok(0)=>(),
            // Past isize::MAX bytes Rust's own Vec panics the same way.
            Ok(3)=>panic!("capacity overflow"),
            other=>panic!("ce_canonical refused {other:?}"),
        }
        let loans=[frame.as_slice(),self.url.as_bytes(),fragment.as_slice()];
        let mut bytes=vec![0;result[0] as usize];
        let mut rest=bytes.as_mut_slice();
        for part in parts {
            let at=part.first as usize;
            let source=&loans[part.source as usize][at..at+part.count as usize];
            for piece in source.chunks(1<<24) {
                let (out,next)=rest.split_at_mut(piece.len());
                assert_eq!(k::ce_inspect_chunk(piece,out),Ok(true));
                rest=next;
            }
        }
        assert!(rest.is_empty());
        for id in result[2].to_le_bytes() {
            match id {
                0=>(),
                1=>boundary_violations.push("Host.flight"),
                2=>boundary_violations.push("Ledger.queue"),
                3=>opaque.push("CoreEngine.native"),
                _=>unreachable!()
            }
        }
        CanonicalCore {bytes,opaque,boundary_violations,
            work_items: result[1] as usize,work_bytes: result[0] as usize}
