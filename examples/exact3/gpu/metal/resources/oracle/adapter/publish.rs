        let mut metadata = gm_resource_tables::GmPipeline::default();
        let mut entry = gm_resource_tables::GmArchiveEntry::default();
        assert!(gm_resource_tables::gm_resources_publish(&item, &mut metadata, &mut entry).unwrap());
        if entry.descriptor != 0 {
            let seal = prepared.seal;
            let key = archive_key(&seal, &prepared.stages, &prepared.desc);
            self.archive.push((seal, key, prepared.descriptor));
        }
