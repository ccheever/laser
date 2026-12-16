        let exact = listed.by_path.find(written);
        let endings;
        let found: &[u32] = if !written.contains("::") {
            listed.by_short.find(written)
        } else if !exact.is_empty() && !near.has(Seed::EndingBeforePath) {
            exact
        } else {
            endings = listed.suffix(written);
            &endings
        };
