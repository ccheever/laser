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
        let mut work=0;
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
        let mut bytes=vec![0;self.url.len()+fragment.len()+75];
        let mut result=[0;3];
        let status=k::ce_canonical(seeds,vp.width.to_bits(),vp.height.to_bits(),vp.font.to_bits(),
            self.url.as_bytes(),env.fold.posture,env.fold.cols,env.fold.rows,env.fold.separating,
            env.regions.present,env.keyboard_height.to_bits(),self.window.rooted,
            self.window.back_to_first_tab,self.session.is_some(),&fragment,work as u64,
            self.view.generation,self.next_turn_index(),cfg!(exact_native),acked,flight,stamp,
            self.queue.len() as u64,self.window.intents.len() as u64,
            self.window.surface_messages.len() as u64,&mut bytes,&mut result).unwrap();
        assert_eq!(status,0);
        bytes.truncate(result[0] as usize);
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
