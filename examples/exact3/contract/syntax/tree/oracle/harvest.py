"""Log method arguments in a disposable copy. The oracle links stock Rust."""
import os, shutil
from pathlib import Path
src = Path(os.environ["RUST_TREE"])
shutil.copytree(src, "work", symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
root = Path("work/contract/syntax/src")
with (root/"lib.rs").open("a") as out:
    out.write(r'''
fn tree_capture(code: &str, a: &str, b: &str) {
    use std::io::Write;
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var("CS_CAPTURE").unwrap()).unwrap();
    let hex = |s: &str| s.bytes().map(|x| format!("{x:02x}")).collect::<String>();
    writeln!(f, "{} {} {}", code, hex(a), hex(b)).unwrap();
}
''')
for path, name, args in [
    ("state", "state_of", 'attr, ""'),
    ("state", "state_attr", "state, property"),
    ("part", "part_attr", "part, property"),
]:
    file = root/(path+".rs")
    code = file.read_text()
    i = code.index("{", code.index("fn "+name+"("))+1
    file.write_text(code[:i]+f'\n    crate::tree_capture("{name}", {args});'+code[i:])
