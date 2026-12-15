            let previous: Vec<_> = self.view.covered_headers.iter().copied().collect();
            let next: Vec<_> = next_covered.iter().copied().collect();
            let keys = |items: &[exact_core::SlotId]| items.iter()
                .map(|id| (u64::from(id.generation)<<32)|u64::from(id.slot)).collect::<Vec<_>>();
            let mut gone=vec![0;previous.len()];
            let mut added=vec![0;next.len()];
            let mut counts=[0;2];
            assert!(k::ce_publish_covered(&keys(&previous),&keys(&next),&mut gone,&mut added,&mut counts).unwrap());
            if counts!=[0,0] {
                let leaving:Vec<_>=gone[..counts[0] as usize].iter().map(|&i|previous[i as usize]).collect();
                let entering:Vec<_>=added[..counts[1] as usize].iter().map(|&i|next[i as usize]).collect();
