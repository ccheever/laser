fn main() {
    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("S").unwrap()
    );
    println!("cargo:rustc-link-lib=static=tiles");
    println!(
        "cargo:rerun-if-changed={}/libtiles.a",
        std::env::var("S").unwrap()
    );
}
