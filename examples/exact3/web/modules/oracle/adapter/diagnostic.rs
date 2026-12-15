fn bridge_error(dir: &str, manifest: &[u8], result: i64, stack: &mut [u8]) -> String {
    if result == -10 {
        return "bridge.json must list embed.mjs".into();
    }
    let mut dst = vec![0; 256];
    loop {
        match k::web_world_bridge_diagnostic(manifest, stack, &mut dst).unwrap() {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            n if n > 0 => {
                dst.truncate(n as usize);
                return format!("{dir}/bridge.json: {}", String::from_utf8(dst).unwrap());
            }
            _ => return format!("{dir}/bridge.json: invalid game manifest ({result})"),
        }
    }
}
