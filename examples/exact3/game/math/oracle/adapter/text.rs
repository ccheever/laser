// Materialize static shader strings before rustc needs the constants.
include!(concat!(env!("O"), "/native/math.rs"));
include!("materialize.rs");
fn main() {
    materialize(|name, bytes| std::fs::write(format!("{name}.wgsl"), bytes).unwrap());
}
