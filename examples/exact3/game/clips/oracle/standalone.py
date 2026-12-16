from source import joined
"""Build and execute only the committed K and its committed input corpus."""
import os, re, subprocess, sys, tempfile
from pathlib import Path

here=Path.cwd()
out=Path(tempfile.mkdtemp(prefix=here.name+"-k-",dir=os.environ["CARGO_TARGET_DIR"]))
print(out,flush=True)
from samples import verify
print("Mutation provenance",verify(),flush=True)
subprocess.run([os.environ["LASER"],"check",here/"space.lsrk"],check=True)
subprocess.run([os.environ["LASER"],"check",here/"walk.lsrk"],check=True)
for manifest in ["modules","indexed.modules"]:
    if not (here/manifest).exists(): continue
    name=manifest.split(".")[0]
    path=out/(name+".lsrk")
    source=joined(here, manifest)
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",source,re.M)
    assert names and len(names)==len(set(names))
    path.write_text(source)
    build=[os.environ["LASER"],"build",path,"--release","--lean"]
    subprocess.run([*build,"--target=native64","--emit-abi",name+"-abi"],cwd=out,check=True)
    subprocess.run([*build,"--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg",
                    "stack-size=1048576","-o",name+".wasm"],cwd=out,check=True)
    if name=="modules": subprocess.run(["node",here/"oracle/packed.mjs",out/"modules.wasm"],check=True)
    subprocess.run([sys.executable,"-B","oracle/mutate.py",*(["indexed"] if name=="indexed" else [])],check=True)
