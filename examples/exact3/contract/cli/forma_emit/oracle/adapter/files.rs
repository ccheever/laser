    let kind=request["kind"].as_str().unwrap().to_owned();
    let mut files: Vec<(String,String)> = match request["sources"].as_array() {
        Some(sources)=>sources.iter().map(|f| (
            f["name"].as_str().unwrap().into(),
            f["text"].as_str().unwrap().into(),
        )).collect(),
        None=>vec![(
            request["name"].as_str().unwrap_or("source").into(),
            request["source"].as_str().unwrap().into(),
        )],
    };
    files.sort();
