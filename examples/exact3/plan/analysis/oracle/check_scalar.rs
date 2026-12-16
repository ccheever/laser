// Run the same Wasm bodies against independent Node execution. Only
// public Rust authority values are constructed outside this ABI check.
include!("authority.rs");
const PROD: bool = BuildAuthority::PRODUCTION.is_development();
fn main() {
    assert!(!PROD);
    assert!(!std::hint::black_box(BuildAuthority::PRODUCTION).is_development());
    #[cfg(feature = "dev-authority")]
    let code = include_bytes!("linked_authority.code");
    #[cfg(not(feature = "dev-authority"))]
    let code = include_bytes!("production_authority.code");
    #[cfg(feature = "dev-authority")]
    println!("{}", BuildAuthority::development_linked().0 as u32);
    for tag in (0..256).chain([i32::MAX as u32, 1 << 31, u32::MAX]) {
        println!("{}", wasm::invoke(code, &[tag, 0]));
    }
}
