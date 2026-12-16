pub use crate::bridge::library::*;
pub fn line(args: &[String]) -> Vec<u8> {
    crate::parse::CommandLine::new(args).packet
}
pub fn web_args() -> (Vec<String>, bool) {
    let mut words = crate::args::arguments(&std::env::args_os().skip(2).collect::<Vec<_>>());
    let valid = words.findings.is_empty();
    if valid {
        words.argv.remove(0);
    } else {
        words.argv.clear()
    }
    (words.argv, valid)
}
