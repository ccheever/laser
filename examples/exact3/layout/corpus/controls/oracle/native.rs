mod lc {
    include!(concat!(env!("LC_LIB"), "/controls.rs"));
}
fn main() {
    std::panic::set_hook(Box::new(|p| {
        if !p.to_string().contains("TryFromIntError") {
            eprintln!("{p}");
        }
    }));
    controls::lc_controls::differential()
}
