        let mut counts=self.work.map_or([0;3], |w| w.get());
        let next=scene_k::ffi::scene_input_count(self.work.is_some(),counts[0] as u64,
                   counts[1] as u64,counts[2] as u64).unwrap() as usize;
        if let Some(work)=self.work {
            // Preserve this caller's overflow-checks setting on the wrap edge.
            // Checked builds must panic before the Cell is modified.
            if next==0 { let _=counts[2]+1; }
            counts[2]=next;
            work.set(counts);
        }
