            let slot=|x:u64|exact_core::SlotId{slot:x as u32,generation:(x>>32) as u32};
            let resolved:Vec<_>=projection.tables.sides.covered.keys()
                .filter_map(|&node|numbers.resolve(&reader,node as u32))
                .map(|id|(u64::from(id.generation)<<32)|u64::from(id.slot)).collect();
            if let Some((gone,added))=self.view.covered_headers.publish_headers(&resolved) {
                let leaving:Vec<_>=gone.into_iter().map(slot).collect();
                let entering:Vec<_>=added.into_iter().map(slot).collect();
