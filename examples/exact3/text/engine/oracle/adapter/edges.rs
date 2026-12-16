    fn edge_query(&self, target: usize, last: usize, left: usize, right: usize,
                  mode: u32) -> engine_k::TeEdgeQuery {
        let mut q = engine_k::te_edge_begin(
            self.edges.len() as u64, target as u64, last as u64,
            left as u64, right as u64, mode,
        ).unwrap();
        while q.phase != 0 {
            let edge = &self.edges[q.at as usize];
            // Only a scan of tied edges requests the typed payload.
            let (tag, flag) = if q.phase == 3 {
                let (tag, flag) = edge.kind.tag_and_flag();
                (tag, flag != 0)
            } else {
                (0, false)
            };
            assert!(engine_k::te_edge_step(&mut q, edge.bytes.start as u64, tag, flag).unwrap());
        }
        q
    }

    // The edge vector is ordered. Inspect its last key before narrowing.
    fn wide_edges(&self) -> bool {
        self.edges.last().is_some_and(|e| e.bytes.start > u32::MAX as usize)
    }

    pub(crate) fn edges_at(&self, byte: usize) -> impl Iterator<Item = &Item> {
        let range = if self.wide_edges() {
            let q = self.edge_query(byte, 0, 0, 0, 0);
            q.first as usize..q.lo as usize
        } else {
            let span = engine_k::te_flow_edge_range(&self.edge_keys(), byte as u64).unwrap();
            span.start as usize..(span.start + span.count) as usize
        };
        self.edges[range].iter()
    }

    pub(crate) fn opening_decorations_at(&self, byte: usize) -> impl Iterator<Item = bool> + '_ {
        self.edges_at(byte).filter_map(|edge| {
            let (tag, flag) = edge.kind.tag_and_flag();
            if edge.bytes.start <= u32::MAX as usize {
                let value = engine_k::te_flow_decoration(tag, flag != 0).unwrap();
                return (value >= 0).then_some(value != 0);
            }
            match engine_k::te_edge_decoration(tag, flag != 0).unwrap() {
                0 => None,
                1 => Some(false),
                2 => Some(true),
                _ => unreachable!(),
            }
        })
    }

    pub(crate) fn opens_inline_at(&self, byte: usize) -> bool {
        self.edge_query(byte, 0, 0, 0, 1).answer == 2
    }

    pub(crate) fn resumes_outer_text_at(&self, byte: usize) -> bool {
        self.edge_query(byte, 0, 0, 0, 1).answer == 1
    }

    pub(crate) fn same_text_item(&self, left: usize, right: usize) -> bool {
        if !self.wide_edges() {
            return engine_k::te_flow_same_run(&self.edge_keys(), self.byte(left) as u32,
                self.byte(right) as u32, self.style(left) as u32, self.style(right) as u32).unwrap();
        }
        self.edge_query(self.byte(left), self.byte(right),
                        self.style(left), self.style(right), 2).answer != 0
    }
