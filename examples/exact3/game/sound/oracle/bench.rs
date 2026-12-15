mod port {
    include!("adapter/lib.rs");
}
use exact_game_audio::Audio;
use exact_game_session::Session;
use std::hint::black_box;
fn main() {
    let mut owner = Session::new(0, 0);
    let bank = Audio::new().bus("effects");
    macro_rules! time {
        ($s:expr) => {{
            let mut sound = $s;
            let start = std::time::Instant::now();
            let mut h = 0u64;
            for _ in 0..200000 {
                black_box(&mut sound).sounds();
                h = h.wrapping_add(
                    black_box(&sound.output)
                        .iter()
                        .map(|&b| b as u64)
                        .sum::<u64>(),
                );
            }
            println!("{} {h}", start.elapsed().as_nanos());
        }};
    }
    if std::env::args().nth(1).unwrap() == "Rust" {
        time!(exact_game_sound::Sound::new(&bank, owner.reader()))
    } else {
        time!(port::Sound::new(&bank, owner.reader()))
    }
}
