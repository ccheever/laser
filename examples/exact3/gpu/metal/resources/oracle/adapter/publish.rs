        if entry.descriptor != 0 {
            let seal = prepared.seal;
            let key = archive_key(&seal, &prepared.stages, &prepared.desc);
            self.archive.push((seal, key, prepared.descriptor));
        }
