"""Stage a disposable GPU workspace. Neither Cargo nor the adapter writes the reference."""
import hashlib, os, re, shutil
from pathlib import Path

def test_count(log):
    matches=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",log)
    assert matches
    return {key:sum(map(int,group)) for key,group in zip(("passed","failed","ignored"),zip(*matches))}

def integrate(s,run):
    tree=s/"overlay"
    gpu=Path(os.environ["RUST_TREE"]).resolve()/"gpu"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(gpu,tree,ignore=shutil.ignore_patterns("target",".git"))
    installed=[]
    for f in sorted(Path("oracle/adapter").glob("*.rs")):
        shutil.copyfile(f,tree/"vulkan/src"/f.name)
        installed.append(f.name)
    # Keep the generated unsafe ABI out of the tests' forbid(unsafe_code) scope.
    digest=hashlib.sha256((s/"libgv.a").read_bytes()).hexdigest()[:16]
    lib=s/f"libgv_bridge-{digest}.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","gv_bridge",s/"abi/gv.rs",
         "-L",f"native={s}","-l","static=gv","-o",lib],"bridge.log")
    flags=f"--extern=gv_bridge={lib}"
    env={**os.environ,"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags,"CARGO_TARGET_DIR":str(s/"overlay-target")}
    args=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-gpu-vulkan","--manifest-path"]
    stock=run([*args,gpu/"Cargo.toml"],"stock.log")
    log=run([*args,tree/"Cargo.toml"],"overlay.log",env=env)
    def names(text):
        return sorted(re.findall(r"^test (.+?) \.\.\. (?:ok|ignored.*)$",text,re.M))
    assert names(stock)==names(log) and test_count(stock)==test_count(log)
    assert "test timing::tests::the_eleventh_picture_evicts_the_oldest ... ok" in log
    return dict(stock=test_count(stock),overlay=test_count(log),adapters=installed,
                dependent="not run",rung3=False)
