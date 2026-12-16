        let data = crate::targets_binding::write(&buffer.0,cli_k::cli_targets_package_loans);
        let mut fields = crate::targets_binding::Fields(&data);
        let mut uses = Vec::new();
        while !fields.0.is_empty() {
            let index = fields.word();
            let name = strings[fields.word()];
            let operations = (0..fields.word()).map(|_| strings[fields.word()]).collect();
            uses.push((index,PackageUse {name, metadata:self.package_metadata[&index].as_ref(), operations}));
        }
        uses
