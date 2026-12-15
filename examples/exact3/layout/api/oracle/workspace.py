"""Scratch workspace overlays for input collection and for adapter tests."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

RUST = Path(os.environ.get("RUST_TREE",".")).resolve()
API = Path(__file__).resolve().parents[1]
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "layout-api"
OUT.mkdir(exist_ok=True, parents=True)
os.environ["TMPDIR"] = str(OUT)


def mirror(name):
    # Cargo sees the pinned workspace structure and lock file. Copy only the
    # package being instrumented. Tests and fixtures in that copy stay intact.
    work = OUT / name
    for part in ["", "layout"]:
        here = work / part
        here.mkdir(exist_ok=True)
        for src in (RUST / part).iterdir():
            if src.name in (["api"] if part else ["layout", "target", "Cargo.lock"]):
                continue
            dst = here / src.name
            if not dst.is_symlink():
                dst.symlink_to(src, target_is_directory=src.is_dir())
    shutil.copyfile(RUST / "Cargo.lock", work / "Cargo.lock")
    src = RUST / "layout/api"
    dst = work / "layout/api"
    shutil.copytree(src, dst, dirs_exist_ok=True)
    return work


def method(text, name, before="", after="", body=None, start=0):
    """Locate a body in the pinned source while leaving all test text alone."""
    pos = text.index("fn " + name + "(", start)
    left = text.index("{", pos)
    depth = 1
    right = left
    while depth:
        right += 1
        depth += (text[right] == "{") - (text[right] == "}")
    if body is None:
        body = before + text[left+1:right] + after
    return text[:left+1] + body + text[right:]


def suite(work, package, *flags, env=None, label=None):
    cmd = ["cargo", "test", "--offline", "--locked", "--release", "-p", package, *flags]
    log = OUT / f"{work.name}-{label or package}.log"
    with log.open("w") as f:
        p = subprocess.run(cmd, cwd=work, env={**os.environ, "CARGO_TARGET_DIR": str(OUT / ("target-" + work.name)),
                                             "CARGO_NET_OFFLINE": "true", **(env or {})},
                           stdout=f, stderr=subprocess.STDOUT)
    data = log.read_text()
    if p.returncode:
        print(data[-4000:])
        p.check_returncode()
    counts = re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored", data)
    assert counts, log
    result = dict(command=" ".join(cmd), passed=sum(int(x[0]) for x in counts),
                  ignored=sum(int(x[2]) for x in counts), failed=0)
    print(work.name, result, flush=True)
    return result


def harvest():
    work = mirror("harvest")
    src = work / "layout/api/src"
    with (src / "lib.rs").open("a") as f:
        f.write('\npub mod la_trace;\n')
    shutil.copyfile(API / "oracle/trace.rs", src / "la_trace.rs")
    path = src / "types.rs"
    text = path.read_text().replace("pub const fn", "pub fn").replace("pub(crate) const fn", "pub(crate) fn")
    trace = "crate::la_trace::"
    for fn in ["anonymous_text", "is_anonymous_text", "owner"]:
        text = method(text, fn, trace+"save(&[2,self.index,self.generation]);")
    for fn in ["is_vertical", "is_unsupported"]:
        text = method(text, fn, trace+"save(&[3,self as u32,0]);")
    text = method(text,"reversed_physical_axes",trace+"save(&[3,self.mode as u32,self.direction as u32]);")
    for fn in ["node_no_own_inline_basis", "node_fixed_px_inline"]:
        text = method(text,fn,trace+"save(&[4,self.node_flags as u32]);")
    for fn in ["for_alignment","horizontal"]:
        args = "0,0,0" if fn=="for_alignment" else "container as u32,item as u32,height.raw() as u32"
        text = method(text,fn,trace+f"baseline(self,last,{args});")
    text = method(text,"replace","let prev=*self;",trace+"deps(prev,old,new,*self);")
    text = method(text,"replace","let prev=*self;",trace+"hints(prev,old,new,*self);",start=text.index("impl SubtreeHints"))
    text = method(text,"counts_equal","let equal = {", "}; crate::la_trace::equal(self,other,equal); equal")
    path.write_text(text)
    path = src / "job.rs"
    text = method(path.read_text(),"charge",trace+"save(&[6,self.remaining,self.spent,units]);",start=path.read_text().index("impl Budget {"))
    path.write_text(text)
    path = src / "ratio.rs"
    text = method(path.read_text(),"new",trace+"save(&[7,1,width.to_bits(),height.to_bits(),0,0]);")
    text = method(text,"preferred",trace+"save(&[7,value.is_some() as u32,value.map_or(0,|v| v.width.to_bits()),value.map_or(0,|v| v.height.to_bits()),0,0]);")
    text = method(text,"transfer",trace+"save(&[7,1,self.width.to_bits(),self.height.to_bits(),from.raw() as u32,to_width as u32]);")
    path.write_text(text)
    path = src / "host.rs"
    text = path.read_text().replace("let metrics = source.measure([None; 2])?;",
        "let reply=source.measure([None; 2]); crate::la_trace::host(axes,reply); let metrics=reply?;")
    text = method(text,"used",trace+"used(self.axes,self.extent,rect,end_margin);")
    path.write_text(text)
    path = src / "leaf.rs"
    text = method(path.read_text(),"fixed",trace+"save(&[17,size[0].raw() as u32,size[1].raw() as u32]);",start=path.read_text().index("impl LeafMetrics"))
    path.write_text(method(text,"valid","let answer={","}; crate::la_trace::valid(*self,known,answer); answer",start=text.index("impl LeafMetrics")))
    path = src / "style/resolve.rs"
    path.write_text(method(path.read_text(),"resolve_length",trace+"lookup(value,basis);"))
    path = src / "job.rs"
    text = path.read_text()
    path.write_text(method(text,"new",trace+"save(&[6,units,0,0]);",start=text.index("impl Budget {")))
    from storage.collect import install, unpack
    stores = install(src)
    log = OUT / "observed.tsv"
    log.write_text("")
    counts = suite(work,"exact-layout","--","--include-ignored",env={"LA_LOG":str(log),"LA_STORE":str(stores)})
    counts["storage"]=unpack(stores)
    lines = sorted(set(log.read_text().splitlines()))
    inputs = sorted(set(line.split("\t")[1] for line in lines), key=lambda s:tuple(map(int,s.split())))
    (OUT / "inputs.txt").write_text("\n".join(inputs)+"\n")
    print("unique per-test observations",len(lines),"distinct inputs",len(inputs))
    counts.update(observations=len(lines), inputs=len(inputs),
                  threads=len({line.split("\t")[0] for line in lines}))
    return counts


if __name__ == "__main__":
    harvest()
