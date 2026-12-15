mod native;
include!(concat!(env!("S"), "/wide/wide.rs"));

fn main() {
    native::run()
}
