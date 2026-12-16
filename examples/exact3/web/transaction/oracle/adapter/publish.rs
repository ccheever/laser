        let tag=(!integrity.is_empty()).then(||regions::import_map_markup(&integrity));
        let range=crate::tx_patch::file_publish(tx_files,&doc.file,patched.as_bytes(),
            tag.as_ref().map(|(html,_)|html.as_str()))?;
        if let Some((_,digest))=tag{
            import_map.insert(doc.file.clone(),(range,digest));
        }
