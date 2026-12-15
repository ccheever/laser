fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    controls::lc_controls::record();
}
