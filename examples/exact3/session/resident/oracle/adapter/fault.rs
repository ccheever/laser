fn fault(mode: &str, binding: &str) -> bool {
    static MODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    MODE.get_or_init(|| std::env::var("RESIDENT_FAULT").unwrap_or_default())
        .split_once('/').is_some_and(|p| p==(mode,binding))
}
