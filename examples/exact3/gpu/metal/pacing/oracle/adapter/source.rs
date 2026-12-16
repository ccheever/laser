fn choose_source(available: bool, ca_available: bool) -> u32 {
    gm_detach::gm_pacing_source(available, ca_available).unwrap()
}
