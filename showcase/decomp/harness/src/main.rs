fn main() {
    if let Err(error) = decomp_harness::timing::cli() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
