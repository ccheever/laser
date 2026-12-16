"""Compile the private Rust lookup verbatim on an isolated ABI projection."""
from pathlib import Path
import os


def scalar(dest, run, bench=False):
    src = (Path(os.environ["RUST_TREE"])/"session/src/hosts/undo.rs").read_text()
    body = src[src.index("pub(super) struct AcceptedEdit"):src.index("impl SavedSplice")]
    body += src[src.index("pub(super) fn argument_splice"):src.index("trait InverseInputs")]
    body += "struct Held { edits: Vec<AcceptedEdit> }\n"
    body += src[src.index("impl Held {"):src.index("    fn undo(")] + "}\n"
    flags = []
    entry = "emit_heads(); emit_links(&mut Held { edits:Vec::new() });"
    if bench:
        run("rustc","--crate-type=rlib","--crate-name=ses_bindings","--edition=2021","-O",
            dest/"session.rs","-o",dest/"libses_bindings.rlib")
        flags = ["--extern", f"ses_bindings={dest}/libses_bindings.rlib","-L",dest,"-lstatic=session"]
        body += Path("oracle/bench.rs").read_text()
        entry = "bench();"
    path = dest/"lookup.rs"
    path.write_text("""
#![allow(dead_code)]
mod original {
pub struct SourceSplice {
    file: String, start: usize, was: String, written: String, after_sha256: String
}
""" + body + Path("oracle/head.rs").read_text() + """
pub fn probe() { """ + entry + """ }
}
fn main() { original::probe(); }
""")
    run("rustc", "--edition=2021", "-O", *flags, path, "-o", dest/"lookup")
    return run(dest/"lookup")


def generated(dest,run,rounds=1000000):
    for path in (Path(os.environ["RUST_TREE"])/"session/host/src").rglob("*.rs"):
        src=path.read_text()
        if "pub fn splice_range(" in src:
            i=src.index("pub fn splice_range(")
            break
    else:
        raise RuntimeError("missing Rust splice_range")
    driver=dest/"generated.rs"
    driver.write_text(src[i:src.index("\n}",i)+2]+"\n"+Path("oracle/generated.rs").read_text())
    run("rustc","--crate-type=rlib","--crate-name=ses_bindings","--edition=2021","-O",
        dest/"session.rs","-o",dest/"libses_bindings.rlib")
    run("rustc","--edition=2021","-O","--extern",f"ses_bindings={dest}/libses_bindings.rlib",
        "-L",dest,"-lstatic=session",driver,"-o",dest/"generated")
    cases,bad=map(int,run(dest/"generated",str(rounds)).split())
    assert cases==rounds and bad>0
    return {"each_of_design_undo_expect_revision_refusal":cases,"invalid_utf8":bad}
