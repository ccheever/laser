// Print the pinned toolchain's whitespace scalars for the Wasm comparison.
fn main() {
    for c in char::MIN..=char::MAX {
        if c.is_whitespace() {
            println!("{}", c as u32);
        }
    }
}
