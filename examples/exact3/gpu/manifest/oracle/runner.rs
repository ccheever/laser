// Compile once. Relink the two independent Rust harnesses with each K archive.
#[path = "compare.rs"]
mod compare;
#[path = "scale.rs"]
mod scale;
#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    compare::main();
    scale::main();
    0
}
