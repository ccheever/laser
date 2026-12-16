"""Use the plan owner's image implementation in the scratch engine graph."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys

group = Path(__file__).resolve().parents[2]
vendor = group/"vendor/plan"
adapter = vendor/"codec/oracle/adapter"
sys.path.insert(0, str(adapter.parent))
from source import source

work = Path.cwd()
tree = Path(sys.argv[1]).resolve()
original = Path(os.environ["RUST_TREE"]).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
assert tree.is_relative_to(target) and work.is_relative_to(target)
assert (tree/"plan").is_symlink() and (tree/"plan").resolve() == original/"plan"
assert not (tree/"Cargo.lock").is_symlink()  # app_provider owns the scratch lock now
for p in ("inputs", "overlay"):
    if Path(p).exists():
        shutil.rmtree(p)
shutil.copytree(original/"plan", "inputs/plan")
entry = "\n".join((adapter/(name+".lsrk")).read_text() for name in ("encode","decode","catalog"))
Path("image.lsrk").write_text(source(entry, ["plan_table_name","plan_codec_table_digest"]))
args = [os.environ["LASER"],"build","image.lsrk","--release","--lean","--static-lib","libimage.a",
        "--emit-abi","imageabi","--symbol-prefix","ah_window_plan_"]
result = subprocess.check_output(args,text=True)
print(result.splitlines()[0],flush=True)
counts = re.search(r"LEAN (\d+)/(\d+)",result) or re.search(r"(\d+)/(\d+) CheckIr sites approved",result)
a,b = map(int,counts.groups())
Path("provider.json").write_text(json.dumps(dict(approved=a,residual=b-a,command=" ".join(["$LASER",*args[1:]]))))
env=dict(os.environ,RUST_TREE=str(work/"inputs"),PLAN_RUSTC=shutil.which("rustc"))
subprocess.run([sys.executable, adapter/"overlay.py"],env=env,check=True)
# Add a path dependency for both the build script and the runtime. Global
# --extern flags would recompile unrelated dependencies of every writer.
plan=Path("overlay/plan")
lib=plan/"plan-codec-k"
lib.mkdir()
shutil.copyfile("imageabi/image.rs",lib/"lib.rs")
shutil.copyfile("libimage.a",lib/"libimage.a")
(lib/"Cargo.toml").write_text("""[package]
name = "plan-codec-k"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
(lib/"build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=image");
    println!("cargo:rerun-if-changed=libimage.a");
}
""")
manifest=plan/"Cargo.toml"
body=manifest.read_text()
for section in ("[dependencies]", "[build-dependencies]"):
    body=body.replace(section, section+'\nplan-codec-k = { path = "plan-codec-k" }')
manifest.write_text(body)
lock=tree/"Cargo.lock"
body=lock.read_text()
at=body.index('dependencies = [',body.index('name = "exact-plan"'))+len("dependencies = [")
lock.write_text(body[:at]+'\n "plan-codec-k",'+body[at:]+'\n[[package]]\nname = "plan-codec-k"\nversion = "0.1.0"\n')
(tree/"plan").unlink()
plan.rename(tree/"plan")
