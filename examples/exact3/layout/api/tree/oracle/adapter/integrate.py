"""Use the lead's scratch-only workspace copy and stock suite runner."""
import os, sys, shutil
from pathlib import Path
from run_tree import api, here, out, rust, run
sys.path.append(str(api/"oracle"))
import workspace as ws

def integrate():
    ws.OUT=out
    os.environ["TMPDIR"]=str(out)
    work=ws.mirror("tree_overlay")
    src=work/"layout/api/src"
    folder=here/"oracle/adapter"
    children=src/"style/children.rs"
    tests=children.read_text().split("#[test]",1)[1]
    children.write_text((folder/"children.rs").read_text()+"\n#[test]"+tests)
    style=src/"style.rs"
    s=style.read_text()
    s=ws.method(s,"renders_text",body="tree_k::la_rendered_text(text.as_bytes(),white_space as u32).unwrap()")
    s=s[:s.index("#[derive(Default)]\npub struct TextScan")]+(folder/"scan.rs").read_text()+s[s.index("const TEXT_PART_BYTES"):]
    style.write_text(s)
    wasm=out/"wasm"
    wasm.mkdir(exist_ok=True)
    target="wasm32-unknown-unknown"
    run("clang","--target="+target,"-ffreestanding","-DLASER_FREESTANDING",
        "-ffp-contract=off","-std=c11","-O3","-c","tree.c","-o",wasm/"tree.o")
    run("llvm-ar","rcs",wasm/"libtree.a",wasm/"tree.o")
    def binding(path,*args):
        lib=path/"libtree_k.rlib"
        run("rustc","--edition=2024","--crate-type=rlib","--crate-name=tree_k","-Copt-level=3",
            *args,out/"tree.rs",f"-Lnative={path}","-lstatic=tree","-o",lib,cwd=rust)
        return f"-Ldependency={path} --extern=tree_k={lib}"
    flags=binding(out)
    env={"CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS":flags, "RUSTDOCFLAGS":flags,
         "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS":binding(wasm,"--target",target)}
    return [ws.suite(work,p,"--","--include-ignored",env=env)
            for p in ["exact-layout","exact-layout-flex"]]
