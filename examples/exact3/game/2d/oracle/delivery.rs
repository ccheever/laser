#[path = "src/refusal.rs"]
mod refusal;
use refusal::{Argument, Refusal};
fn capture(id: u32, call: impl FnOnce() + std::panic::UnwindSafe) {
    let r = std::panic::catch_unwind(call)
        .unwrap_err()
        .downcast::<Refusal>()
        .unwrap();
    print!(
        "delivery {id} {} {}",
        r.code[1..].parse::<u32>().unwrap(),
        r.arguments.len()
    );
    for (i, a) in r.arguments.iter().enumerate() {
        let (t, value) = match a {
            Argument::Unsigned(x) => (1, *x),
            Argument::Signed(x) => (2, *x as u64),
            Argument::Float(x) => (3, *x as u64),
            Argument::Text(_) => (4, i as u64),
            _ => unreachable!(),
        };
        print!(" {t} {} {}", value as u32, (value >> 32) as u32);
    }
    println!();
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // calls
}
