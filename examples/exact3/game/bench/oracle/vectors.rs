use exact_game_bench as reference;
fn main() {
    let mut x = 0xc0de_u32;
    let mut bytes = Vec::new();
    for i in [0, 1, 63, 64, 511, 512, 24999, 199999, u32::MAX].into_iter()
        .chain((0..128).map(|_| {x=x.wrapping_mul(1664525).wrapping_add(1013904223); x})) {
        bytes.extend(i.to_le_bytes());
        bytes.extend(reference::scramble(i).to_le_bytes());
    }
    emit("mix", &bytes, 137);
}
fn emit(tag:&str, bytes:&[u8], n:usize) {
    print!("{tag} {n} ");
    for b in bytes {print!("{b:02x}");}
    println!();
}
