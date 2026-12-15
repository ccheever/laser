use exact_studio_api::*;
fn main() {
    let b = Bounds::DECLARED;
    println!("pub fn test_st_declared() -> bool:\n\treturn st_declared(true)=={} and st_declared(false)=={}", b.live,b.refreshes);
}
