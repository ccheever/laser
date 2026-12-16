fn slot() -> Slot {
    Slot { store:7, generation:3, root:2, next:6, files:[0,4], logs:[0,4], ids:[0,5],
        firsts:[0,1], frames:[0,4096], ..Slot::default() }
}
fn unit(head:bool) -> Vec<u8> {
    use exact_store_web::native as stock;
    stock::slot_bytes(stock::Slot { store:7, generation:3, root:2, next:6, files:[0,4],
        logs:[0,4], ids:[0,5], firsts:[0,1], frames:[0,4096], ..Default::default() },head)
}
fn image() -> Vec<u8> {
    let mut b=unit(false);
    b.resize(28672,0);
    b
}
fn selector() -> Vec<u8> {
    use exact_store_web::native as stock;
    stock::selector_bytes(stock::Selector{partition:1,store:7})
}
fn manifest() -> Vec<u8> {
    exact_store_web::native::manifest_shown(1,2,6,[0,4]).unwrap()
}
