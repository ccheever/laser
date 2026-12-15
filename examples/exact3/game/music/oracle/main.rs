#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }
use exact_game_core::Tick;
use exact_game_music::*;
fn main() {
    let mut seed = 7u64;
    for i in 0..100000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let tick = if i < 120 { i } else { seed.min(u64::MAX-1) };
        let (rate, hz) = if i < 120 {(44100,120)} else {(seed as u32,(seed >> 32) as u32 | 1)};
        assert_eq!(k::game_music_tick(tick,rate,hz).unwrap() as usize, tick_frame_count(Tick(tick),rate,hz));
    }
    println!("100000 tick intervals matched");
}
