    pub fn find_by_test_id(&self, test_id: &str) -> Vec<u32> {
        let mut rows = Vec::new();
        let mut pool = Vec::new();
        for node in self.preorder_nodes() {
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
