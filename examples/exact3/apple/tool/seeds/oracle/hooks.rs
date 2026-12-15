mod original;
fn main() {
    for emit in [false, true] {
        for writer in [original::emit_release_session_stubs, original::emit_release_image_stub] {
            let mut bytes = String::new();
            writer(&mut bytes, emit);
            println!("{bytes:?}");
        }
    }
}
