"""Private-method comparisons beyond pacing, using original Rust definitions."""
import os
from pathlib import Path


def harvest(work, workspace, run):
    root=work/"observations"
    package=workspace(root)
    paths=[]
    for name,src in [("fault","fault.rs"),("names","native/names.rs")]:
        with (package/"src"/src).open("a") as out:
            out.write("\n"+Path("core/oracle",name+".rs").read_text())
        trace=root/(name+".txt")
        trace.unlink(missing_ok=True)
        os.environ["FH_"+name.upper()+"_TRACE"]=str(trace)
        paths.append(trace)
    published=root/"publish.txt"
    published.unlink(missing_ok=True)
    os.environ["FH_PUBLISH_TRACE"]=str(published)
    paths.append(published)
    with (package/"src/native/names.rs").open("a") as out:
        out.write("\n"+Path("core/oracle/writes.rs").read_text())
    writes=root/"writes.txt"
    writes.unlink(missing_ok=True)
    os.environ["FH_WRITE_TRACE"]=str(writes)
    paths.append(writes)
    output=run("rung2","cargo","test","--offline","--locked","--release",
               "-p","exact-store-file-host","--features","observe","--lib","fh_core_","--","--test-threads=1",cwd=root)
    assert "4 passed; 0 failed; 0 ignored" in output, output
    return "".join(path.read_text() for path in paths)


def splice(text, start, end):
    pos=text.index(start)
    return text[:pos]+text[text.index(end,pos):]


def adapt(package):
    fault=package/"src/fault.rs"
    src=splice(fault.read_text(),"impl Kind {","#[derive(Clone)]\npub(super) struct Fault")
    src=splice(src,"    pub fn step(","\n}\n\nfn image(")
    fault.write_text(src+"\n"+Path("core/oracle/adapter/fault.rs").read_text())

    names=package/"src/native/names.rs"
    src=splice(names.read_text(),"#[inline(always)]\npub(super) fn tally(","/// The file operations counted")
    src=splice(src,"    /// Every file operation answers","    /// Reader-invisible work")
    src=splice(src,"    /// A failure stops the writer","    pub fn armed(")
    src=splice(src,"    /// A call begins:","    /// Every sync,")
    src=splice(src,"    /// Syncs the descriptor that wrote","    /// Random bits from the kernel")
    src=splice(src,"    /// Random bits from the kernel", "    /// A file's or a session's")
    assert src.count("file.write_all_at(b, at)")==1
    src=src.replace("file.write_all_at(b, at)","fh_positioned(file, at, b)")
    names.write_text(src+"\n"+Path("core/oracle/adapter/names.rs").read_text())
