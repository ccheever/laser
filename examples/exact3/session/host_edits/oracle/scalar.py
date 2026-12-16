"""Compile the private Rust lookup verbatim on an isolated ABI projection."""
from pathlib import Path
import os
import json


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
    # Use the pinned edit and digest bodies verbatim, including Rust's
    # split_terminator semantics. Let Cargo select matching dependencies.
    root=Path(os.environ["RUST_TREE"])
    code=["use std::ops::Range; use sha2::{Sha256,Digest};",src[i:src.index("\n}",i)+2]]
    for file,names in [("session/src/edit.rs",["fn line_start(","fn line_end(","pub(crate) fn changed_lines("]),
                       ("contract/cli/src/map.rs",["pub fn plan_digest(bytes:"])]:
        text=(root/file).read_text()
        for name in names:
            start=text.index(name)
            code.append(text[start:text.index("\n}",start)+2])
    from reference import reference
    code.append(reference(root))
    parts=Path("oracle/adapter/parts.rs").read_text()
    parts=parts.replace("PAGE: usize = 1 << 20;","PAGE: usize = 3;").replace("HASH_PAGE: usize = PAGE;","HASH_PAGE: usize = 64;")
    code.append("mod parts {\n"+parts+"\n}")

    driver.write_text("\n".join(code+[Path("oracle/generated.rs").read_text()]))
    messages=run("cargo","build","--locked","--offline","-p","sha2@0.10.9","--message-format=json",cwd=root)
    libs=[Path(name) for item in map(json.loads,messages.splitlines())
          for name in item.get("filenames",[]) if name.endswith(".rlib")]
    sha,=[name for name in libs if name.name.startswith("libsha2")]
    flags=["--extern","sha2="+str(sha)]+["-Ldependency="+str(path) for path in sorted({x.parent for x in libs})]
    rsp=dest/"sha.rsp"
    rsp.write_text("\n".join(flags)+"\n")
    run("rustc","--crate-type=rlib","--crate-name=ses_bindings","--edition=2021","-O",
        dest/"session.rs","-o",dest/"libses_bindings.rlib")
    run("rustc","--edition=2021","-O","--extern",f"ses_bindings={dest}/libses_bindings.rlib",
        "@"+str(rsp),"-L",dest,"-lstatic=session",driver,"-o",dest/"generated")
    cases,bad=map(int,run(dest/"generated",str(rounds)).split())
    assert cases==rounds and bad>0
    return {"paged_comparisons_per_operation":cases,"per_entry":{key:cases for key in ("design","undo","expect","revision","refusal","splice","inverse")},"invalid_utf8":bad}
