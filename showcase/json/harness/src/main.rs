fn main() {
    if let Err(e) = json_harness::timing::cli() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
