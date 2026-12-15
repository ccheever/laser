use exact_game_scene::*;
fn main() {
    let mut bytes = Vec::new();
    let mut n = 0;
    let mut x = 0xbad5eed_u32;
    for name in ["", "walk", "run", "gait", "clip-be7b4a22a7740d14", "clip-a530dd7e19b682cf",
                 "field", "moth", "wall.west", "west/light", "a/b.2", "é", "雪", "a\0b"]
        .into_iter().map(str::to_string).chain((0..64).map(|_|{
            x=x.wrapping_mul(1664525).wrapping_add(1013904223); format!("k{x}")
        })) {
        let id=SceneId::named(&name).0;
        assert_eq!(id,PrefabId::named(&name).0);
        bytes.extend(id.to_le_bytes());
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend(name.as_bytes());
        n+=1;
    }
    emit("names", &bytes, n);
}
fn emit(tag:&str, bytes:&[u8], n:usize) {
    print!("{tag} {n} ");
    for b in bytes {print!("{b:02x}");}
    println!();
}
