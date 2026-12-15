use audio_ffi::{ga_named, named};

fn main() {
    const SENTINEL: u64 = named(b"sound", 19);
    assert_eq!(SENTINEL, 19);
    let name = std::hint::black_box(b"sound");
    let id = named(name, 19);
    assert_ne!(id, SENTINEL);
    assert_eq!(id, ga_named(name).unwrap());
}
