fn main() {
    let path=std::env::var("MEASURE_WORK").unwrap();
    println!("cargo:rerun-if-env-changed=MEASURE_WORK");
    println!("cargo:rerun-if-changed={path}/libmeasure.a");
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=measure");
}
