        let flags = edges.join_start as u32 | ((edges.join_end as u32)<<1)
            | ((edges.hyphen as u32)<<2) | ((joining as u32)<<3);
        let reports = caps.unsafe_to_break as u32 | ((caps.unsafe_to_concat as u32)<<1);
        // Every valid cluster is strictly below the paragraph end.
        // An oversized cut is above them all. Keep the wide index for
        // safe_at and pass the upper sentinel to K for selection.
        let cut=|i:usize| u32::try_from(i).unwrap_or(u32::MAX);
        let row = engine_k::te_cached_run_on_line(self.run.bytes.start.try_into().expect("run start"),self.run.bytes.end.try_into().expect("run end"),
            self.run.level.0.into(),cut(range.start),cut(range.end),flags,reports,
            self.safe_at(range.start),self.safe_at(range.end)).unwrap();
        if row.mode == 0 {
            let index = |key| self.search(row.direction,key,None).lo as usize;
            return LineSource::Cached(index(row.start)..index(row.end));
        }
        LineSource::Shape(IsolatedShape::new(&self.run,style,row.start as usize..row.end as usize,range,
            Edges {join_start:row.edges&1!=0,join_end:row.edges&2!=0,hyphen:row.edges&4!=0}))
    }
}
