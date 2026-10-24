use std::io;

fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let code = laser_cli::run_os(&args, &mut io::stdin().lock(), &mut io::stdout());
    std::process::exit(code);
}
