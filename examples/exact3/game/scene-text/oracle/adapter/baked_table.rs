        let mut pool = Vec::new();
        let mut values = Vec::new();
        let mut projected = Vec::new();
        for (key, value) in &p.rows {
            let at = pool.len().try_into().unwrap();
            pool.extend_from_slice(key.as_bytes());
            let past = pool.len().try_into().unwrap();
            values.extend_from_slice(&value.bytes);
            projected.push(st_k::StKey { at, past, major: values.len() as u64, minor: 0 });
        }
        let n = projected.len();
        let mut ids = vec![0; n];
        let mut rank = vec![0; n];
        let mut keys = vec![0; n];
        let mut at = vec![0; n];
        let mut order = vec![0; n];
        let mut rows = vec![0; values.len()];
        assert!(st_k::st_table(&pool, &projected, &values, &mut ids, &mut rank,
            &mut keys, &mut at, &mut order, &mut rows).unwrap());
