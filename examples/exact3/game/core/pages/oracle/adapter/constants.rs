// Only compile-time bindings. Shape, wire and game effects call K at runtime.
#![allow(dead_code, unused_imports)]
mod pages {
    include!(env!("PAGES_ABI"));
}
fn main() {
    let map = pages::gc_paged_map_shape(false).unwrap();
    let entry = pages::gc_paged_map_shape(true).unwrap();
    let inline = pages::gc_pages_inline().unwrap();
    println!("pub(crate) const MAP_ID: u64 = {map};");
    println!("const ENTRY_ID: u64 = {entry};");
    println!("const MAP_INLINE: bool = {inline};");
    println!("pub(crate) const SHARED_IDS: [u64; 2] = [MAP_ID, ENTRY_ID];");
}
