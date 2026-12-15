// Capture the CLI's private module without changing its text, stdout, stderr or exit choice.
use std::cell::RefCell;
use std::process::ExitCode;
thread_local! {
    static OUT: RefCell<String> = RefCell::default();
    static ERR: RefCell<String> = RefCell::default();
}
macro_rules! print { ($($a:tt)*) => { crate::OUT.with(|d| std::fmt::Write::write_fmt(&mut *d.borrow_mut(),format_args!($($a)*)).unwrap()) }; }
macro_rules! println { () => { crate::OUT.with(|d| d.borrow_mut().push('\n')) }; ($($a:tt)*) => { crate::OUT.with(|d| {
    let mut target=d.borrow_mut();
    std::fmt::Write::write_fmt(&mut *target,format_args!($($a)*)).unwrap();
    target.push('\n');
}) }; }
macro_rules! eprint { ($($a:tt)*) => { crate::ERR.with(|d| std::fmt::Write::write_fmt(&mut *d.borrow_mut(),format_args!($($a)*)).unwrap()) }; }
macro_rules! eprintln { ($($a:tt)*) => { crate::ERR.with(|d| {
    let mut target=d.borrow_mut();
    std::fmt::Write::write_fmt(&mut *target,format_args!($($a)*)).unwrap();
    target.push('\n');
}) }; }
mod vocab;
#[cfg(k)]
#[allow(unused_imports)]
mod vocab_k {
    include!("tryabi/tryout.rs");
}
#[cfg(k)]
mod port {
    include!("adapter/vocab.rs");
}
fn capture(f: fn(&[String]) -> ExitCode, args: &[String]) -> (u8, String, String) {
    let code = f(args);
    let value = (0..=2).find(|&i| code == ExitCode::from(i)).unwrap();
    (value, OUT.take(), ERR.take())
}
fn main() {
    let input = std::fs::read_to_string("inputs.json").unwrap();
    let keys: Vec<Vec<String>> = serde_json::from_str(&input).unwrap();
    let mut bad = 0usize;
    for args in keys {
        let expected = capture(vocab::run, &args);
        #[cfg(k)]
        {
            let got = capture(port::run, &args);
            if got != expected {
                bad += 1;
                std::eprintln!("mismatch {args:?} expected {expected:?} got {got:?}");
            }
        }
        std::println!("{}", serde_json::to_string(&(args, expected)).unwrap());
    }
    if bad != 0 {
        std::process::exit(7);
    }
}
