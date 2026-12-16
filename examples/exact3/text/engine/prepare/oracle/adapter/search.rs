        let hyphens = self.spaced_hyphens();
        let mut search = engine_k::TePrepareBound::default();
        let mut key = 0;
        loop {
            assert!(engine_k::te_prepare_bound(&mut search, hyphens.len() as u64, key, end as u64, false).unwrap());
            if search.request == 0 { break; }
            key = hyphens[search.index as usize].end as u64;
        }
        hyphens.get(search.index as usize).filter(|h|
            engine_k::te_prepare_discretionary(start as u64, end as u64, self.flow.cells.len() as u64,
                h.cell as u64, h.end as u64).unwrap()
        )
