use exact_game_audio_player::*;
fn main(){
    let mut seed=33u32;
    for rate in [0,1,999,1000,1999,2000,8000,24000,44100,48000,192000,u32::MAX]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed})) {
        println!("ply_stretch({rate})=={}",stretch(rate));
    }
}
