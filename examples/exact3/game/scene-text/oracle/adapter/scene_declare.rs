        let mut keys = crate::index::Index::default();
        for (_, part) in parsed {
            if matches!(part.kind, Kind::Scene | Kind::Prefab(_)) {
                keys.push(&part.name.text, 0, 0);
            }
        }
        let (probes, codes) = keys.classify(0, (self.seeds.has(Seed::IdsInScenesAlone) as u32) << 1);
        self.probe(probes);
        let mut codes = codes.into_iter().enumerate();
        let mut accepted = vec![0usize; codes.len()];
