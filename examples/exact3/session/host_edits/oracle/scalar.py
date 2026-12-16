"""Compile the private Rust lookup verbatim on an isolated ABI projection."""
from pathlib import Path
import os


def scalar(dest, run):
    src = (Path(os.environ["RUST_TREE"])/"session/src/hosts/undo.rs").read_text()
    body = src[src.index("pub(super) struct AcceptedEdit"):src.index("impl SavedSplice")]
    body += src[src.index("pub(super) fn argument_splice"):src.index("trait InverseInputs")]
    path = dest/"lookup.rs"
    path.write_text("""
#![allow(dead_code)]
mod original {
pub struct SourceSplice {
    file: String, start: usize, was: String, written: String, after_sha256: String
}
""" + body + Path("oracle/head.rs").read_text() + """
pub fn probe() { emit_heads(); }
}
fn main() { original::probe(); }
""")
    run("rustc", "--edition=2021", "-O", path, "-o", dest/"lookup")
    return run(dest/"lookup")
