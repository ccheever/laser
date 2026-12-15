// Native host for the same two no-input exports as the Wasm example.
#![allow(dead_code)]
mod k {
    include!(env!("K_BINDINGS"));
}
fn main() {
    println!(
        "{:#018x} {:#018x}",
        k::ga_audio_digest().unwrap(),
        k::ga_audio_heard_digest().unwrap()
    );
}
