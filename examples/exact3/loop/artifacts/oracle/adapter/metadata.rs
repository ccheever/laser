        let metadata=capture_before(root,&metadata_args,deadline)?;
        let words:Vec<_>=cargo.words.iter().map(String::as_str).collect();
        let named=option_values(&words,"--package","-p");
        let excluded=option_values(&words,"--exclude","--exclude");
        let mut decoded=vec![0;metadata.len()];
        let selected=art_abi::lo_artifacts_metadata(metadata.as_bytes(),&artifact_frame(&named),
            &artifact_frame(&excluded),flags&16!=0,&mut decoded).unwrap();
        let has_doctests=match selected {
            0=>return Err(format!("artifact-package-selection: no package resolves from {named:?} excluding {excluded:?}; use an existing workspace package name with -p").into()),
            1=>false,
            2=>true,
            _=>return Err(artifact_json_error(metadata.as_bytes(),selected).into())
        };
