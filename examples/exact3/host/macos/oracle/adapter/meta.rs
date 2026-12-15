pub(crate) fn plist_fields(c: &MacosAppConfig, menus: &str) -> Vec<u8> {
    pack(&[c.name.clone(),c.executable_name(),c.bundle_id.clone(),c.version.clone(),
        c.build_number.clone(),c.minimum_os.clone(),c.start_url.clone(),
        c.workspace.as_ref().map(|w|serde_json::to_string(w).unwrap()).unwrap_or_default(),
        menus.to_string()])
}

pub(crate) fn dimensions(c: &MacosAppConfig) -> [u64;4] {
    let w = &c.window;
    [w.width.to_bits(), w.height.to_bits(), w.min_width.to_bits(), w.min_height.to_bits()]
}
