fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    engine::lc_record();
    lines::lc_record();
}
