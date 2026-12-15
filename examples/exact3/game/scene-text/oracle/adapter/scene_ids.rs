        let mut keys = crate::index::Index::default();
        for (path, _) in &paths {
            keys.push(path, 0, 0);
        }
        let (probes, codes) = keys.classify(2, 0);
        self.probe(probes);
        for ((path, at), code) in paths.iter().zip(codes) {
            if code != 0 {
                let first = code as u32 as usize;
                let label = format!("{} > {path}", self.label(i));
                let fault = one_id(&paths[first].0, path, label).expected("paths whose ids differ");
                self.fail(self.infos[i].file, *at, fault);
            }
        }
