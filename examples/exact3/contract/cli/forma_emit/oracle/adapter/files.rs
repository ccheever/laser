    let kind=request["kind"].as_str().unwrap().to_owned();
    let files=match request["sources"].as_array() {
        Some(sources)=>source_pairs(&sources.iter().flat_map(|f| [
            f["name"].as_str().unwrap(),
            f["text"].as_str().unwrap(),
        ]).collect::<Vec<_>>(),false),
        None=>source_pairs(&[
            request["name"].as_str().unwrap_or_default(),
            request["source"].as_str().unwrap(),
        ],request["name"].is_null()),
    };
