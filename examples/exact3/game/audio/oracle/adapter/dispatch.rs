use audio_ffi::{ga_named, named};

fn main() {
    const SENTINEL: u64 = named(b"sound", 19);
    assert_eq!(SENTINEL, 19);
    let name = std::hint::black_box(b"sound");
    let id = named(name, 19);
    assert_ne!(id, SENTINEL);
    assert_eq!(id, ga_named(name).unwrap());
    const BANK: u32 = audio_ffi::mode_bank(1, 0);
    assert_eq!(BANK, 0);
    assert_eq!(audio_ffi::mode_bank(1, 0), 259);
}
