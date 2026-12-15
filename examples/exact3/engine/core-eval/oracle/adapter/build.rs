fn main() {
    let out = std::env::var("S").unwrap() + "/out";
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=ce");
    println!("cargo:rustc-link-lib=static=redirect");
    println!("cargo:rerun-if-changed={out}/libredirect.a");
    println!("cargo:rerun-if-changed={out}/redirect.rs");
    println!("cargo:rerun-if-changed={out}/libce.a");
    println!("cargo:rerun-if-changed={out}/ce.rs");
}
