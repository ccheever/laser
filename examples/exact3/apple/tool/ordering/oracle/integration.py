"""Scratch-only overlay. Preserve every original test byte."""
from pathlib import Path
import json,os,re,subprocess,sys,shutil

work=Path(os.environ["TMPDIR"]).resolve()
tree=work/"exact3"
rust=Path(os.environ["RUST_TREE"]).resolve()
module=Path("apple/tool/src/build/order_file.rs")
tool=tree/"apple/tool"

def adapter():
    raw=(rust/module).read_bytes()
    tests=raw[raw.index(b"#[cfg(test)]"):]
    return b"\n".join([Path("oracle/adapter/"+s+".rs").read_bytes() for s in ("pure","host")]+[tests])

def suite(package,name,opts,filters=()):
    cmd=["cargo","test","--offline","--locked","-p",package,*opts,"--","--test-threads=1",*filters]
    env=os.environ.copy()
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    home=work/"home"
    home.mkdir(exist_ok=True)
    env.update(HOME=str(home),ORDER_LIB=str(work),CARGO_NET_OFFLINE="true",
               CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    env["TMPDIR"]=os.environ["CARGO_TARGET_DIR"]
    log=work/(name+".log")
    with log.open("w") as f:
        result=subprocess.run(cmd,cwd=tree,stdout=f,stderr=subprocess.STDOUT,env=env)
    text=log.read_text(errors="replace")
    summaries=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",text)
    if "--lib" in opts: summaries=summaries[-1:]
    row=dict(command=" ".join(cmd),status=result.returncode,suites=len(summaries))
    for i,key in enumerate(("passed","failed","ignored","measured","filtered")):
        row[key]=sum(int(x[i]) for x in summaries)
    print(name,row,flush=True)
    if not summaries or result.returncode:
        row["failures"]=[s for s in text.splitlines() if s.endswith(" ... FAILED")]
        # Keep the full raw output under the selected scratch directory.
        # Exclude changing durations and thread ids from the tracked excerpt.
        excerpt=text[text.rfind("---- "):] if "---- " in text else text[-2800:]
        excerpt=re.sub(r"\(\d+\) panicked at","panicked at",excerpt)
        excerpt=re.sub(r"; finished in [0-9.]+s","",excerpt)
        row["output"]=excerpt[-2800:].replace(str(work),"$WORK").replace(str(rust),"$RUST_TREE").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
        print(row["output"],flush=True)
    return row

def reference_control(row):
    """Repeat only named failing library cases with the original Rust module."""
    names=[m[1] for line in row.get("failures",[]) if (m:=re.fullmatch(r"test ([a-zA-Z0-9_:]+) \.\.\. FAILED",line))]
    if not names: return None
    build=tool/"build.rs"
    assert build.read_bytes()==Path("oracle/adapter/build.rs").read_bytes()
    assert (tree/module).read_bytes()==adapter() and not (rust/"apple/tool/build.rs").exists()
    build.rename(work/"save-build.rs")
    try:
        shutil.copyfile(rust/module,tree/module)
        return suite("exact-apple-tool","control",["--lib"],["--exact",*names])
    finally:
        (tree/module).write_bytes(adapter())
        (work/"save-build.rs").rename(build)

def integrate():
    assert (tree/module).read_bytes()==(rust/module).read_bytes()
    for p in ["ordering_cases.rs","ordering_ref.rs"]:
        (tool/"examples"/p).unlink(missing_ok=True)
    assert not (tool/"build.rs").exists()
    shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")
    (tree/module).write_bytes(adapter())
    skip="terminating_an_exited_process_is_done_and_a_refused_signal_is_not"
    rows=[]
    def add(*args):
        rows.append(suite(*args))
        (work/"suites.json").write_text(json.dumps(rows,indent=2))
    pkg="exact-apple-tool"
    add(pkg,"assigned",["--lib"],["order_file::tests::","build::launch_link_tests::"])
    add(pkg,"external",["--no-fail-fast","--test","plan_bytes","--test","core_decoupling"])
    if sys.platform=="darwin":
        add("exact-macos","dependent",["--no-fail-fast"])
    else:
        add("exact-session-ios","dependent",["--lib"])
    add(pkg,"library",["--lib"],["--skip",skip])
    return rows

if __name__=="__main__":
    integrate()
