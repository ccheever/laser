impl StyleTree {
    fn parent_idx(&self, idx: usize) -> Option<usize> {
        self.graph.parent(idx)
    }
    fn read_source(
        &self,
        origin: usize,
        id: StyleId,
        mut mode: u32,
    ) -> (Option<usize>, &StyleProps, bool) {
        let mut idx = origin;
        let mut candidate = None;
        let mut start = 2;
        loop {
            let local = &self.nodes[idx].style;
            let parent = self.parent_idx(idx);
            let op = k::ks_tree_cascade(
                mode,
                local.mask.has(id),
                local.written.has(id),
                id.inherited(),
                parent.is_some(),
                start,
                self.document_style.mask.has(id),
            )
            .unwrap();
            match op {
                0 => return (None, local, false),
                1 => return (Some(idx), local, false),
                2 => idx = parent.unwrap(),
                3 | 5 => return (None, candidate.unwrap(), false),
                4 => {
                    idx = origin;
                    mode = 4
                }
                6 => return (None, &self.document_style, false),
                7 => return (None, &self.nodes[origin].style, false),
                8 => return (None, local, true),
                9 => {
                    candidate = if mode == 4 {
                        self.text_style_start(idx, false).filter(|s| s.mask.has(id))
                    } else {
                        self.style_starts(idx).find(|s| s.mask.has(id))
                    };
                    start = u32::from(candidate.is_some());
                    continue;
                }
                _ => unreachable!(),
            }
            candidate = None;
            start = 2
        }
    }
    fn inherited_source(&self, idx: usize, id: StyleId) -> Option<usize> {
        self.read_source(idx, id, 0).0
    }
    fn computed_source(&self, idx: usize, id: StyleId) -> &StyleProps {
        self.read_source(idx, id, 1).1
    }
    fn says(&self, idx: usize, id: StyleId) -> bool {
        self.read_source(idx, id, 2).2
    }
}
