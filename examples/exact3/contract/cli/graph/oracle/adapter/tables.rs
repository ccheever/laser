        let entries: Vec<_>=std::fs::read_dir(&strings).into_iter().flatten().filter_map(Result::ok).collect();
        let mut bytes=Vec::new();
        let names: Vec<_>=entries.iter().map(|entry| {
            let first=u32::try_from(bytes.len()).unwrap();
            bytes.extend_from_slice(entry.file_name().as_encoded_bytes());
            cli_k::tables::CliGraphWord{first,last:bytes.len().try_into().unwrap()}
        }).collect();
        let mut order=vec![0u32;names.len()];
        let count=cli_k::tables::cli_graph_table_order(&bytes,&names,&mut order).unwrap();
        let tables=order[..usize::try_from(count).unwrap()].iter().map(|&id| entries[id as usize].path());
