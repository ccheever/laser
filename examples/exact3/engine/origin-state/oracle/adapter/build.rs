fn main() {
    for name in ["state", "time"] {
        let dir = format!("{}/{}", std::env::var("S").unwrap(), name);
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={dir}/lib{name}.a");
    }
}
