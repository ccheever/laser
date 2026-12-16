fn main() {
    // Shop selects both Android-only cfgs and app-modules in build.sh.
    if std::env::var_os("CARGO_FEATURE_APP_MODULES").is_some() {
        println!("cargo:rustc-cfg=exact_native_views");
        println!("cargo:rustc-cfg=exact_local_calls");
    }
    println!("cargo:rerun-if-env-changed=AH_ADAPTER");
    if let Ok(path) = std::env::var("AH_ADAPTER") {
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rustc-link-lib=static=fields");
        println!("cargo:rerun-if-changed={path}/libfields.a");
    }
}
