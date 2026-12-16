    pub fn new(run: Run, shaped: ShapedRun) -> Self {
        crate::work::finish(Self::from_reply(run, shaped, &mut Default::default(), true))
    }

    pub(crate) async fn build(run: Run, shaped: ShapedRun, work: &mut crate::work::Work) -> Self {
        Self::from_reply(run, shaped, work, false).await
    }

    async fn from_reply(run: Run, shaped: ShapedRun, work: &mut crate::work::Work, normalize: bool) -> Self {
        let n = shaped.glyphs.len();
        let mut job = engine_k::te_cached_run_new(run.level.0.into(), n.try_into().unwrap(), run.bytes.end.try_into().unwrap()).unwrap();
        let mut dst = Vec::new();
        while job.stage < 2 {
            charge!(work);
            if job.stage == 1 && dst.is_empty() { dst.resize(n + 1, 0); }
            let i = job.index as usize;
            let previous = shaped.glyphs[i.saturating_sub(1)].cluster;
            assert!(engine_k::te_itemize_cache_step(&mut job, previous, shaped.glyphs[i].cluster, &mut dst).unwrap());
        }
        if job.stage == 3 && dst.is_empty() { dst.resize(n + 1, 0); }
        let count = engine_k::te_itemize_cache_finish(&job, normalize, &mut dst).unwrap();
        assert!(count >= 0);
        let safe = SafeBits::from_run(shaped.unsafe_to_break.as_deref(), shaped.unsafe_to_concat.as_deref(),
            if job.stage == 2 { n } else { job.written as usize });
        dst.truncate(count as usize);
        Self {run, glyphs: shaped.glyphs, font: shaped.font, safe,
              clusters: (count != 0).then(|| dst.into_boxed_slice())}
    }

    pub fn clear_safety(&mut self) {
        self.safe = match engine_k::te_clear_safety().unwrap() {
            0 => SafeBits::AllUnsafe, _ => unreachable!(),
        }
    }

    fn search(&self, mode: u32, key: u32, table: Option<&[u32]>) -> engine_k::TeItemizeSearch {
        let n = table.map_or(self.glyphs.len(), |c|c.len());
        let mut job = engine_k::te_itemize_search(mode, key, n.try_into().unwrap(), self.run.bytes.start.try_into().expect("run start")).unwrap();
        while job.lo != job.hi {
            let i = job.index as usize;
            let byte = table.map_or_else(||self.glyphs[i].cluster, |c|c[i]);
            assert!(engine_k::te_itemize_probe(&mut job, byte).unwrap());
        }
        job
    }

    pub fn cluster_start(&self, byte: usize) -> usize {
        let job = self.search(0, byte as u32, self.clusters.as_deref());
        engine_k::te_cluster_start(&job, self.clusters.is_none(), byte as u64, self.run.bytes.end.try_into().expect("run end")).unwrap() as usize
    }

    pub fn safe_at(&self, byte: usize) -> bool {
        let job = self.search(1, byte as u32, self.clusters.as_deref());
        let (tag,words): (u32,&[u64]) = match &self.safe {
            SafeBits::AllUnsafe => (0,&[]), SafeBits::AllSafe => (1,&[]),
            SafeBits::Inline(w) => (2,core::slice::from_ref(w)), SafeBits::Heap(w) => (3,w)
        };
        engine_k::te_safe_at(&job, byte as u64, self.run.bytes.start.try_into().expect("run start"), self.run.bytes.end.try_into().expect("run end"), tag, words).unwrap()
    }
