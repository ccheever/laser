"""Instrument input boundaries in an isolated tree. Answers come from stock Rust."""
from pathlib import Path
import os, shutil, struct, sys

base = Path(os.environ["RUST_TREE"])
here = Path.cwd()
copy = here / "work"
if sys.argv[1] == "setup":
    target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    def build_outputs(parent, names):
        return {name for name in names if name in (".git", "target") or (Path(parent)/name).resolve()==target}
    shutil.copytree(base, copy, symlinks=True, ignore=build_outputs)
    crate = copy / "contract/syntax/src"
    with (crate / "lib.rs").open("a") as f:
        f.write(r'''
fn capture(src: &str, origin: Span) {
    use std::io::Write;
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut file = std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var("CS_CAPTURE").unwrap()).unwrap();
    let this = std::thread::current();
    let name = this.name().unwrap_or("-");
    for word in [name.len() as u32, src.len() as u32, origin.line, origin.col, origin.source_id] {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
    file.write_all(name.as_bytes()).unwrap();
    file.write_all(src.as_bytes()).unwrap();
}
''')
    for file, line, origin in [
        ("lexer.rs", "let raw = scan_raw(src);", "origin"),
        ("lex_raw.rs", "let bytes = src.as_bytes();", "crate::Span::point(1,1)"),
    ]:
        path = crate / file
        src = path.read_text()
        assert line in src
        path.write_text(src.replace(line, f"crate::capture(src, {origin});\n    " + line, 1))
else:
    samples = set()
    tests = set()
    count = 0
    with open("harvest.bin","rb") as f:
        while header := f.read(20):
            tn, size, line, col, sid = struct.unpack("<5I",header)
            tests.add(f.read(tn).decode())
            s = f.read(size)
            assert len(s)==size
            samples.add((s,line,col,sid))
            count += 1
    Path("producers.txt").write_text("\n".join(sorted(tests))+"\n")
    with open("inputs.bin","wb") as f:
        for s,line,col,sid in sorted(samples):
            f.write(struct.pack("<4I", len(s),line,col,sid))
            f.write(s)
    print("boundary calls",count,"unique",len(samples),"producers",len(tests),
          "max bytes",max(len(s[0]) for s in samples))
