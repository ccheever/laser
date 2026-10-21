use std::io;

fn main() {
    laser_cli::install_stub_panic_filter();
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let code = laser_cli::run(&args, &mut io::stdin().lock(), &mut io::stdout().lock());
    std::process::exit(code);
}
