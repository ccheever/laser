//! The `laser` command. One executable for check, run, test, fmt, why,
//! query, and the Pilot session. JSON lines by default; `--human` for prose.
//! @ref LLP 0001.003#1-the-laser-command — command table

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") => println!("laser 0.0.1"),
        _ => {
            eprintln!("usage: laser <check|run|test|fmt|why|query|pilot> …");
            std::process::exit(2);
        }
    }
}
