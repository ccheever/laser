    let mut file_index = crate::index::Index::default();
    for (file, _) in files {
        file_index.push(file, 0, 0);
    }
    file_index.build();
    let order: Vec<_> = file_index.indices().iter().map(|&i| i as usize).collect();
