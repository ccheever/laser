"""Use Exact Motion's published K graph and declaration-only adapter."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys

here=Path(__file__).resolve().parents[1]
src=here/"vendor/motion"
root=here.parents[2]
os.chdir(src)
sys.path.insert(0,str(src/"oracle"))
from groups import inputs
from schemas import separate
from fixtures import declarations

oracle=Path("oracle")
adapt=oracle/"adapter"
d=Path(sys.argv[1]).resolve()
abi=d/"abi"
abi.mkdir(parents=True,exist_ok=True)
laser=os.environ["LASER"]
files=inputs()

def call(*args):
    return subprocess.check_output(args,text=True)

def source(keys):
    return "\n".join(files[k].read_text() for k in keys)+"\n"

def build():
    snapshots=sorted((root/"base/snapshot").glob("[0-9][0-9][0-9]"))
    for name,file in files.items():
        if name.startswith("vendor/base/"):
            path=file.relative_to("vendor/base")
            same=[s.name for s in snapshots if (s/path).is_file() and (s/path).read_bytes()==file.read_bytes()]
            print("motion",path,"matches",same,flush=True)
            assert snapshots[-1].name in same
    body,names=separate(source(files),d)
    (d/"motion.lsrk").write_text(body)
    result={"files":list(files),"records":names,"commands":[]}
    for target,flags in [("native",["--symbol-prefix","ah_motion_","--emit-abi",abi,"--static-lib",abi/"libmotion.a"]),
                         ("wasm32",["--target=wasm32","-o",d/"motion.wasm"])]:
        cmd=[laser,"build",d/"motion.lsrk","--release","--lean",*flags]
        result["commands"].append(" ".join(map(str,cmd)).replace(str(d),"$PROVIDER").replace(laser,"$LASER"))
        log=call(*cmd)
        print(log[:300],flush=True)
        a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
        result[target]=dict(approved=a,residual=b-a)
    call("rustc","-O","--edition=2021","--crate-name","laser_motion","--crate-type","rlib",
         abi/"motion.rs","-Lnative="+str(abi),"-lstatic=motion","--out-dir",abi)
    (d/"provider.json").write_text(json.dumps(result,indent=2))

def install(tree):
    target=tree/"motion"
    assert target.is_symlink() and target.resolve()==(Path(os.environ["RUST_TREE"])/"motion").resolve()
    target.unlink()
    shutil.copytree(Path(os.environ["RUST_TREE"])/"motion",target)
    # Reuse the published assembly recipe up to its test-suite launch.
    # No provider test, checkout or source file is modified in place.
    recipe=(oracle/"check.py").read_text()
    scope=dict(globals(),report={"rung1":{"module_sha256":["motion.lsrk","schema.lsrk"]},"rung3":{}},
               workspace=lambda _:tree)
    setup=recipe[recipe.index("entries = "):recipe.index("libm = ")]
    helpers=recipe[recipe.index("def link_adapter("):recipe.index("def cross_checks(")]
    body=recipe[recipe.index("def integrate():"):recipe.index('    flags=f"-Ldependency=',recipe.index("def integrate():"))]
    exec(compile(setup+helpers+body,"motion/oracle/check.py","exec"),scope)
    scope["integrate"]()
    lib=target/"src/lib.rs"
    lib.write_text(lib.read_text()+"\nextern crate laser_motion;\n")
    # Cargo propagates dependency search paths to its downstream rustc
    # and rustdoc invocations without changing workspace-wide RUSTFLAGS.
    assert not (target/"build.rs").exists()
    (target/"build.rs").write_text("""
fn main() {
    println!("cargo:rerun-if-env-changed=AH_ADAPTER");
    let path=std::env::var("AH_ADAPTER").unwrap();
    println!("cargo:rustc-link-search=all={path}/motion-provider/abi");
    println!("cargo:rerun-if-changed={path}/motion-provider/abi/liblaser_motion.rlib");
}
""")

if sys.argv[2]=="build":build()
else:install(Path(sys.argv[2]).resolve())
