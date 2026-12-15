fn main(){
    let work=std::env::var("ORDER_LIB").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=ordering");
    println!("cargo:rerun-if-changed={work}/libordering.a");
}
