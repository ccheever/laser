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
    # Keep the exact data declarations and the complete inline test module.
    profile=tree/"vulkan/src/profile.rs"
    original=profile.read_text()
    profile.write_text(original[:original.index("impl Path {")]
                       +original[original.index("/// The API and optional operations"):original.index("impl Profile {")]
                       +Path("oracle/adapter/profile.in").read_text()+"\n"
                       +original[original.index("#[derive(Default)]"):])
    installed.append(profile.name)
    with (tree/"vulkan/src/preflight.rs").open("a") as f:
        f.write(Path("oracle/adapter/bound.in").read_text())
    (s/"bridge.rs").write_text('include!("abi/gv.rs");\npub mod slot {include!("slotabi/gvslots.rs");}\n')
    # Keep the generated unsafe ABI out of the tests' forbid(unsafe_code) scope.
    digest=hashlib.sha256((s/"libgv.a").read_bytes()+(s/"libgvslots.a").read_bytes()).hexdigest()[:16]
    lib=s/f"libgv_bridge-{digest}.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","gv_bridge",s/"bridge.rs",
         "-L",f"native={s}","-l","static=gv","-l","static=gvslots","-o",lib],"bridge.log")
    flags=f"--extern=gv_bridge={lib}"
    env={**os.environ,"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags,"CARGO_TARGET_DIR":str(s/"overlay-target")}
    args=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-gpu-vulkan","--manifest-path"]
    stock=run([*args,gpu/"Cargo.toml"],"stock.log")
    log=run([*args,tree/"Cargo.toml"],"overlay.log",env=env)
    def names(text):
        return sorted(re.findall(r"^test (.+?) \.\.\. (?:ok|ignored.*)$",text,re.M))
    assert names(stock)==names(log) and test_count(stock)==test_count(log)
    assert "test timing::tests::the_eleventh_picture_evicts_the_oldest ... ok" in log
    tests=tree/"vulkan/tests"
    for filename in ("gv_core.rs","gv_time.rs","gv_profile.rs"):
        shutil.copyfile(s/"reference/vulkan/tests"/filename,tests/filename)
    path=s/"integration-vectors"
    result=run([*args,tree/"Cargo.toml","--test","gv_core","--features","surface-tests"],
               "adapter-tests.log",env={**env,"GV_VECTORS":str(path)})
    assert path.read_bytes()==Path("oracle/vectors").read_bytes()
    return dict(adapter_vectors=test_count(result),stock=test_count(stock),overlay=test_count(log),adapters=installed,
                dependent="not run",rung3=False)
