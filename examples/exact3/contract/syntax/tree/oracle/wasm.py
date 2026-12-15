"""Run every parity entry point on the freestanding target as well."""
from pathlib import Path
import os, re, subprocess
code=Path("checks.lsrk").read_text()
names=re.findall(r"^pub fn (test_cs_tree_\w+)\(\) -> bool:",code,re.M)
assert names
code+="\n@export_abi\npub fn cs_tree_run_test(index: u32) -> bool:\n"
for i,name in enumerate(names):
    code+=f"  if index=={i}: return {name}()\n"
Path("suite.lsrk").write_text(code+"  return false\n")
Path("names.txt").write_text("\n".join(names)+"\n")
with open("suite.log","w") as f:
    subprocess.run([os.environ["LASER"],"build","suite.lsrk","--release","--lean","--target=wasm32",
                    "--wasm-export","laser_cs_tree_run_test","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576"],stdout=f,check=True)
subprocess.run(["node",str(Path(__file__).with_name("suite.js"))],check=True)
