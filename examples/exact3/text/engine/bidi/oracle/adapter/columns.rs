    pub fn level(&self, i: usize) -> Option<u8> {
        let value = self.levels.get(i).copied().flatten().unwrap_or(255);
        let level = engine_k::te_bidi_level(self.base,self.levels.is_empty(),value).unwrap();
        (level != 255).then_some(level)
    }
    pub(crate) fn compact(&mut self, keep: bool, uniform: bool) {
        let levels: Vec<_> = self.levels.iter().map(|v|v.unwrap_or(255)).collect();
        let mask = engine_k::te_bidi_compact(self.base,keep,uniform,&levels).unwrap();
        if mask&1 != 0 { self.classes = Vec::new(); }
        if mask&2 != 0 { self.checkpoints = Vec::new(); }
        if mask&4 != 0 { self.levels = Vec::new(); self.original = Vec::new(); }
    }
