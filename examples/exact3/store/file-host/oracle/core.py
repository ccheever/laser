"""Private-method comparisons beyond pacing, using original Rust definitions."""
import os
from pathlib import Path


def harvest(work, workspace, run):
    root=work/"observations"
    package=workspace(root)
    paths=[]
    observers=[
        ("fault", "fault.rs", "fault"),
        ("names", "native/names.rs", "names"),
        ("publish", "native/names.rs", None),
        ("write", "native/names.rs", "writes"),
        ("made", "native/names.rs", "made"),
        ("account", "native/names.rs", "account"),
        ("model", "fault.rs", "model"),
        ("read", "native/names.rs", "reads"),
        ("metadata", "native/names.rs", "metadata"),
        ("control", "native/names.rs", "control"),
    ]
    for key,target,source in observers:
        if source:
            with (package/"src"/target).open("a") as out:
                out.write("\n"+Path("core/oracle",source+".rs").read_text())
        trace=root/(key+".txt")
        trace.unlink(missing_ok=True)
        os.environ["FH_"+key.upper()+"_TRACE"]=str(trace)
        paths.append(trace)
    output=run("rung2","cargo","test","--offline","--locked","--release",
               "-p","exact-store-file-host","--features","observe","--lib","fh_core_","--","--test-threads=1",cwd=root)
    assert "10 passed; 0 failed; 0 ignored" in output, output
    return "".join(path.read_text() for path in paths)


def splice(text, start, end):
    pos=text.index(start)
    return text[:pos]+text[text.index(end,pos):]


def adapt(package):
    fault=package/"src/fault.rs"
    src=splice(fault.read_text(),"impl Kind {","#[derive(Clone)]\npub(super) struct Fault")
    src=splice(src,"    pub fn step(","\n}\n\nfn image(")
    assert src.count("use exact_store_faults::{Files, Image};")==1
    src=src.replace("use exact_store_faults::{Files, Image};","use exact_store_faults::Image;")
    src+="\n"+Path("core/oracle/adapter/model.rs").read_text()
    fault.write_text(src+"\n"+Path("core/oracle/adapter/fault.rs").read_text())

    names=package/"src/native/names.rs"
    src=splice(names.read_text(),"#[inline(always)]\npub(super) fn tally(","/// The file operations counted")
    src=splice(src,"/// A whole file read by name:", "/// A test fails the first operation")
    src=splice(src,"pub(super) fn random_bits()", '#[cfg(any(target_os = "linux", target_os = "android"))]')
    src+="\n"+Path("core/oracle/adapter/read.rs").read_text()
    src=splice(src,"    /// A read of a file", "    /// Takes the exclusive lease")
    src+="\n"+Path("core/oracle/adapter/metadata.rs").read_text()
    src=splice(src,"    /// Every file operation answers","    pub fn armed(")
    src=splice(src,"    pub fn check(&self)", "    pub fn fresh(")
    src=splice(src,"    /// A call begins:","    /// Takes the exclusive lease")
    src=splice(src,"    pub fn fresh(", "    pub fn reserve_run(")
    src=splice(src,"    pub fn mkdir(", "    pub fn put(")
    src+="\n"+Path("core/oracle/adapter/control.rs").read_text()
    src=splice(src,"    /// Syncs the descriptor that wrote","    /// Random bits from the kernel")
    src=splice(src,"    /// Random bits from the kernel", "    /// A file's or a session's")
    assert src.count("file.write_all_at(b, at)")==1
    src=src.replace("file.write_all_at(b, at)","fh_positioned(file, at, b)")
    for old,new in [
        ("name.parent().ok_or(io::ErrorKind::InvalidInput)?", "fh_parent(name)?"),
        ("_n.io.renames += 1;", "_n.fh_work(11, 0, 0);"),
        ("_n.io.unlinks += 1;", "_n.fh_work(9, 0, 0);"),
        ("self.io.fill_log_bytes += bytes;", "self.fh_work(103, at, bytes);"),
        ("self.io.write_calls += 1;\n            self.io.write_bytes += b.len() as u64;",
         "self.fh_work(13, at, b.len() as u64);"),
        ("_n.io.run_allocations += 1;\n                _n.io.run_allocated_bytes += end - from;",
         "_n.fh_work(23, from, end);"),
        ("_n.made.retain(|p| p != name);", "_n.fh_changed(9, &[name]);"),
        ("for made in _n.made.iter_mut().filter(|p| *p == from) {\n                made.clone_from(to);\n            }",
         "_n.fh_changed(11, &[from, to]);"),
    ]:
        assert src.count(old) == 1, old
        src=src.replace(old,new)
    names.write_text(src+"\n"+Path("core/oracle/adapter/names.rs").read_text())

def generated(work, workspace, run, info):
    root = work/"paths"
    module = workspace(root)/"src/native/names.rs"
    with module.open("a") as f:
        f.write("\n"+Path("core/oracle/paths.rs").read_text())
    count = work/"generated.txt"
    count.unlink(missing_ok=True)
    os.environ["FH_GENERATED_PATHS"] = str(count)
    result = run("rung3","cargo","test","--offline","--locked","--release",
                 "--target-dir",work/"paths-target","-p","exact-store-file-host",
                 "--features","observe","--lib","fh_core_paths",cwd=root)
    assert "test native::names::fh_core_paths ... ok" in result
    info["generated_paths"] = int(count.read_text())
    assert info["generated_paths"] >= 1_000_000
