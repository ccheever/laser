    /// A seeded derivation: kind 5 with the seed flags as the mask.
    pub fn record_seeded(p: &Plan, set: &exact_plan::launch_set::LaunchSet, seed: [bool; 3]) {
        let mut output = Vec::new();
        for n in set.visits {
            output.extend(n.to_le_bytes());
        }
        output.extend(format!("{:?}", (&set.rows, &set.refused)).as_bytes());
        let mask = (0..3).map(|i| u128::from(seed[i]) << i).sum();
        save(5, mask, &p.encode(), &output, String::new());
    }
