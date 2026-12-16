use super::*;
use serde_json::json;

#[test]
fn harvest_link() {
    let dir = tempfile::tempdir().unwrap();
    let mut cases = Vec::new();
    for n in 0..8 {
        let (sim, native, account) = (n & 4 != 0, n & 2 != 0, n & 1 != 0);
        let mut args = Vec::new();
        let call = entitle_simulator_native_views(&mut args, &dir.path().join("Hello.app"),
            "org.exact.native", sim, native, account);
        if cfg!(target_os = "macos") { call.unwrap(); }
        cases.push(json!(["entitle", sim, native, account, !args.is_empty()]));
    }
    fs::write(std::env::var("LINK_VECTORS").unwrap(), serde_json::to_vec_pretty(&cases).unwrap()).unwrap();
}
