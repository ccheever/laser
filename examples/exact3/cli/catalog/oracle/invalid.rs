// Invoke the original panic path even when the release crate uses panic=abort.
use exact_cli::{operation, schema, spec::OpSpec};

fn main() {
    let mut args = std::env::args().skip(1);
    let op = OpSpec {
        target: None,
        output: args.next().unwrap().leak(),
        refused: args.next().map(|s| &*s.leak()),
        ..*operation("help").unwrap()
    };
    std::panic::set_hook(Box::new(|info| {
        println!("{}", info.payload_as_str().unwrap());
        std::process::exit(0);
    }));
    let _ = schema::output(&op);
    std::process::exit(2);
}
