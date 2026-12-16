// Test-only instrumentation. Log a successful native return once per
// entry per named libtest thread. Workers with no test name earn no credit.
fn g3_witness(entry: &'static str) {
    use std::{cell::RefCell, collections::BTreeSet, io::Write};
    std::thread_local! {
        static SEEN: RefCell<BTreeSet<&'static str>> = RefCell::new(BTreeSet::new());
    }
    if !SEEN.with(|seen| seen.borrow_mut().insert(entry)) {
        return;
    }
    let thread = std::thread::current();
    let Some(test) = thread.name() else { return };
    if entry == "g3_shadow_receiver_wgsl" {
        if let Some(path) = std::env::var_os("G3_RECEIVER_TRACE") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_clock_") || entry.starts_with("g3_palette_") || entry.starts_with("g3_animation_") {
        if let Some(path) = std::env::var_os("G3_ANIM_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_socket_") || entry.starts_with("g3_at_joint_") {
        if let Some(path) = std::env::var_os("G3_SOCKET_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_model_draw") || entry.starts_with("g3_map_") {
        if let Some(path) = std::env::var_os("G3_MAPS_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_solids_") {
        if let Some(path) = std::env::var_os("G3_PRODUCER_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_atlas_") || entry.starts_with("g3_local_shadow") {
        if let Some(path) = std::env::var_os("G3_ATLAS_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_bounce_") || entry.starts_with("g3_cloud_") || entry=="g3_shadow_receiver_wgsl" || entry.starts_with("g3_ibl_") || entry.starts_with("g3_lighting_")
        || entry=="g3_environment_map_from_bytes" || entry.starts_with("g3_model_draw_")
        || entry.starts_with("g3_effects_") || entry.starts_with("g3_shape_") {
        if let Some(path) = std::env::var_os("G3_SKY_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if entry.starts_with("g3_model") {
        if let Some(path) = std::env::var_os("G3_MODELS_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if ["culling::","phase::","flip::","windings::"].iter().any(|s|test.starts_with(s)) {
        if let Some(path) = std::env::var_os("G3_VISIBILITY_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if test.starts_with("arch::") || test.starts_with("shapes::") || test.starts_with("arch_heightfield::") {
        if let Some(path) = std::env::var_os("G3_GEOMETRY_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if test.contains("effects_and_particles::") || test.starts_with("effects::tests::") {
        if let Some(path) = std::env::var_os("G3_SURFACE_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if test.starts_with("glow::") && entry.starts_with("g3_glow_") {
        if let Some(path) = std::env::var_os("G3_GLOW_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if test.starts_with("cluster") || test.starts_with("lamps::tests::") {
        if let Some(path) = std::env::var_os("G3_CLUSTER_ENTRIES") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(format!("{test}\t{entry}\n").as_bytes())
                .unwrap();
        }
    }
    if !matches!(
        test.split("::").next(),
        Some("shadow" | "shadow_quality" | "cover" | "cascades" | "seams")
    ) {
        return;
    }
    if let Some(path) = std::env::var_os("G3_TEST_TRACE") {
        let row = format!("{test}\t{entry}\n");
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(row.as_bytes())
            .unwrap();
    }
}
