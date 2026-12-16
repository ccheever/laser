#[allow(dead_code)]
mod k {
    include!(env!("REGISTRATION_ABI"));
}
fn main() {
    let fault = std::env::var("GC_REGISTRATION_CONTROL").unwrap_or_default();
    for (game, name) in [
        (0, ""),
        (1, "exact-game-core::registration::field"),
        (2, "exact-game-core::registration::ordinary"),
        (3, "exact-game-core::registration::scratch"),
    ] {
        let mut words = [u64::MAX; 32];
        if fault != "skip" {
            assert!(k::gc_game_register_trace(game, name.as_bytes(), &mut words).unwrap());
        }
        if fault == "replace" {
            words[11] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
