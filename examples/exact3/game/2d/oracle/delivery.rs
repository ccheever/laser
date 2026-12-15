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
    let mut text = Vec::new();
    print!("args {id} {}", r.arguments.len());
    for a in &r.arguments {
        let value = match a {
            Argument::Unsigned(n) => *n,
            Argument::Signed(n) => *n as u64,
            Argument::Float(n) => u64::from(*n),
            Argument::Text(s) => {
                let at = text.len() as u64;
                text.extend_from_slice(s.as_bytes());
                (s.len() as u64) << 32 | at
            }
            _ => unreachable!(),
        };
        print!(" {} {}", value as u32, value >> 32);
    }
    print!(" {}", text.len());
    for byte in text {
        print!(" {byte}");
    }
    println!();
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // calls
}
