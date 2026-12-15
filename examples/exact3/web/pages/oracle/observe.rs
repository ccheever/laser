// Observer used only with the reference modules in the disposable tree.
use std::io::Write;
pub fn hex(s: &str) -> String {
    s.bytes().map(|b|format!("{b:02x}")).collect()
}
pub fn record(line: String) {
    let Some(path)=std::env::var_os("PAGES_CAPTURE") else {return};
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let name=std::thread::current();
    f.write_all(format!("{}\t{line}\n",name.name().unwrap_or("worker")).as_bytes()).unwrap();
}
