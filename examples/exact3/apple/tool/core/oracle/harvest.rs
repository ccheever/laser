use super::*;
use serde_json::json;

fn plan(bits: u32, catalogue: &str, piece: &str) -> CoreArchivePlan {
    let bit = |n: u32| bits & (1u32 << n) != 0;
    let mut p = Selected::of(&BuildAction::LinkOwn(Own::Core))
        .ios_plan(bit(0), (catalogue, "aarch64-apple-ios", piece), bit(10));
    p.images = bit(1);
    p.worlds = bit(2);
    p.tier2 = bit(3);
    p.gestures = bit(4);
    p.tier2_stress_lab = bit(5);
    p.literal_colours = bit(6);
    p.debug_info = bit(7);
    p.appkit_host = bit(8);
    p.mac_reader = bit(9);
    p.ibex_carrier = bit(11);
    p.app_modules = bit(12);
    p.app_module_views = bit(13);
    p.worker_haptics = bit(14);
    p.clipboard_writer = bit(15);
    p.bar_menus = bit(16);
    p.date_picker = bit(17);
    p.select_control = bit(18);
    p.mac_store = bit(19).then(PathBuf::new);
    p
}

#[test]
fn core_harvest() {
    let mut rows = vec![];
    for (c, p) in [("rust", "session"), ("rust", "shown"), ("rust-native", "inputs"),
                   ("rust-typography", "session"), ("rusty", "session"), ("rust", "session2")] {
        for bits in std::iter::once(0).chain((0..20).map(|i| 1 << i)) {
            rows.push(json!(["minimal",bits,c,p,plan(bits,c,p).uses_no_std()]));
        }
    }
    fs::write(std::env::var("CORE_OUTPUT").unwrap(), serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}
