fn probe(entry: &str) -> String {
    let p = properties();
    let raw = native(&p);
    match entry {
        "gv_cache_room" => subject::room(100).to_string(),
        "gv_cache_length" | "gv_cache_open" => {
            let saved = reference::seal(&raw, &p);
            format!("{:?}", subject::open(&saved, &p))
        }
        "gv_cache_seal" => hex(&subject::seal(&raw, &p)),
        "gv_cache_message" => subject::refused_by_driver(vk::Result::ERROR_DEVICE_LOST),
        "gv_cache_warm" => subject::PipelineCacheReport {
            loaded: true,
            created: 1,
            hits: 1,
            ..Default::default()
        }
        .warm()
        .to_string(),
        "gv_cache_read" => format!("{:?}", subject::check_reader(b"abc", 3, 5)),
        _ => unreachable!(),
    }
}
