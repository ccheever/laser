                let mut pool = Vec::new();
                let mut project = |(i, (name, defaulted)): (usize, (&str, bool))| {
                    let at = pool.len().try_into().unwrap();
                    pool.extend_from_slice(name.as_bytes());
                    let past = pool.len().try_into().unwrap();
                    st_k::StKey { at, past, major: i as u64, minor: defaulted as u64 }
                };
                let declared: Vec<_> = fields.iter().map(|m| (m.name.as_str(), m.defaulted))
                    .enumerate().map(&mut project).collect();
                let supplied: Vec<_> = written.iter().map(|(k, _)| (k.text.as_str(), false))
                    .enumerate().map(project).collect();
                let mut order = vec![0; fields.len()];
                let mut slots = vec![0; fields.len()];
                let mut errors = vec![0; written.len()];
                let probes = st_k::st_bind(&pool, &declared, &supplied, &mut order, &mut slots, &mut errors).unwrap();
                self.near.probe(probes.try_into().expect("valid field projection"));
                for ((name, _), error) in written.iter().zip(errors) {
                    match error {
                        1 => {
