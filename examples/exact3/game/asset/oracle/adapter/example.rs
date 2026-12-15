// Exercise the actual K example entry points from the native adapter too.
extern crate ga_ffi as k;
fn main() {
    println!("{} {} {}", k::ga_example_verdicts().unwrap(),
        k::ga_example_model_verdicts().unwrap(), k::ga_example_motion_counts().unwrap());
}
