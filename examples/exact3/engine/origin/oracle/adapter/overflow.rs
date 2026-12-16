// K has already detected overflow and returned the wrapped value. Use the
// host's arithmetic trap policy, including builds with mixed -C settings.
fn signal_overflow() {
    let _ = std::hint::black_box(u32::MAX) + 1;
}
