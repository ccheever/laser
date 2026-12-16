    let nav=closed_modules.remove(NAV_MODULE_KEY);
    let mut sources=Vec::new();
    let mut ends=Vec::new();
    for src in nav.iter().chain(closed_modules.values()){
        sources.extend_from_slice(src.as_bytes());
        ends.push(u32::try_from(sources.len()).unwrap());
    }
    let mut paths=vec![0;54*ends.len()];
    *tx_files=crate::tx_patch::file_output(tx_files.len()+sources.len()+62*ends.len(),|dst|
        transaction_k::web_transaction_files_modules(tx_files,&sources,&ends,&mut paths,dst)).unwrap();
    let mut paths=paths.chunks_exact(54).map(|p|String::from_utf8(p.to_vec()).unwrap());
    let nav_path=nav.map(|_|paths.next().unwrap());
    for (value,path) in closed_modules.values_mut().zip(paths){*value=path;}
    let template_paths=closed_modules;
    let url_map_json=if defer_nav{crate::tx_opt::literal_url_map_json(plan)}else{String::new()};
