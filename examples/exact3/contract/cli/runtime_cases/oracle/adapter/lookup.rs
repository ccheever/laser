    pub fn find_by_test_id(&self, test_id: &str) -> Vec<u32> {
        let index = |id: &u32| self.by_id.get(id)
            .map(|&at| u32::try_from(at).unwrap()).unwrap_or(u32::MAX);
        let roots: Vec<_> = self.roots.iter().map(index).collect();
        let mut links = Vec::new();
        let mut edges = Vec::new();
        for node in &self.nodes {
            links.extend([u32::try_from(edges.len()).unwrap(), node.children.len().try_into().unwrap()]);
            edges.extend(node.children.iter().map(index));
        }
        let mut order = vec![0; self.nodes.len()];
        let len = runtime_preorder::cli_runtime_preorder(&links, &edges, &roots, &mut order).unwrap();
        order.truncate(usize::try_from(len).unwrap());
        let mut rows = Vec::new();
        let mut pool = Vec::new();
        for i in order {
            let node = &self.nodes[i as usize];
            rows.push(node.id);
            for prop in [PropId::TestId, PropId::Text] {
                if let Some(text) = node.props.str(prop) {
                    rows.extend([u32::try_from(pool.len()).unwrap(), text.len().try_into().unwrap()]);
                    pool.extend_from_slice(text.as_bytes());
                } else {
                    rows.extend([u32::MAX, 0]);
                }
            }
        }
        let mut ids = vec![0; 2 + rows.len() / 5];
        let n = runtime_lookup::cli_runtime_lookup(&rows, &pool, test_id.as_bytes(), &mut ids).unwrap();
        ids[2..usize::try_from(n).unwrap()].to_vec()
    }
