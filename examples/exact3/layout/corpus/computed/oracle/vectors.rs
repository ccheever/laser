fn main() {
    std::panic::set_hook(Box::new(|p| {
        if !p.to_string().contains("repeat(") {
            eprintln!("{p}");
        }
    }));
    computed::lc_record();
    observe::lc_record();
}
