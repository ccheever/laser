fn main() {
    let dir = std::env::var("CP_CATALOGUE_ABI").unwrap();
    println!("cargo:rustc-check-cfg=cfg(exact_scene_admission)");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=catalogue");
    println!("cargo:rerun-if-changed={dir}/libcatalogue.a");
    println!("cargo:rerun-if-changed={dir}/../constants");
    let cfg = |name| std::env::var_os(format!("CARGO_CFG_EXACT_{name}")).is_some();
    let mut flags = 0u32;
    for (i, key) in [
        "NATIVE",
        "SCENE_ADMISSION",
        "CANVAS_FIELD_EVENTS",
        "CANVAS_IMAGES",
        "VECTORS",
        "VECTOR_IMAGES",
        "CORE_NO_STD",
    ]
    .iter()
    .enumerate()
    {
        flags |= u32::from(cfg(*key)) << i;
    }
    let inputs = [
        cfg("HOST_APPKIT"),
        cfg("ANDROID_CANVAS"),
        std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "ios",
    ];
    println!("cargo:rerun-if-changed=../../plan/tables/format.json");
    println!("cargo:rerun-if-changed=../../scene/tables/scene.json");
    let result = std::process::Command::new(format!("{dir}/../constants"))
        .env("RUST_TREE", "../..")
        .arg(flags.to_string())
        .args(inputs.map(|v| v.to_string()))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("constants.rs"), result.stdout).unwrap();
}
