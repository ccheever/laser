use exact_sdui_server::validate_first_party_url;

fn original(url: &str, dev: bool) -> u32 {
    match validate_first_party_url(url, dev) {
        Ok(()) => 0,
        Err("invalid URL characters") => 1,
        Err("FirstParty X3RS requires https:// or wss:// in production") => 2,
        Err("invalid or missing host") => 3,
        Err(msg) => panic!("{msg}"),
    }
}

fn first_party() -> Vec<(&'static str, bool)> {
    include!(env!("URL_CASES"))
}
