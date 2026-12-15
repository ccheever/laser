fn main() {
    println!("cargo:rerun-if-env-changed=K_ABI");
    println!("cargo:rerun-if-env-changed=SESSION_PAIR_ABI");
    let (dir, library) = match std::env::var("SESSION_PAIR_ABI") {
        Ok(root) => {
            let name = match env!("CARGO_PKG_NAME") {
                "exact-session-api" => "sa",
                "exact-session-host-engine" => "she",
                _ => unreachable!(),
            };
            (format!("{root}/{name}"), name)
        }
        Err(_) => (std::env::var("K_ABI").unwrap(), "port"),
    };
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static={library}");
    println!("cargo:rerun-if-changed={dir}/lib{library}.a");
}
