"""Use the lead's visibility projection for the private --owner entry."""
from pathlib import Path
import sys
import os
import subprocess

root = Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent / "oracle"))
from shared import internal

def build(name, owner):
    path = root / (name + ".lsrk")
    text = path.read_text().splitlines(keepends=True)
    deps = [root.parent / "shared" / line.split('"')[1] for line in text if line.startswith("from ")]
    if name == "scene": deps[:0] = [root.parent / "shared" / f for f in ("arguments.lsrk",)]
    if name == "pending":
        deps = deps[1:]  # break_ops is generated from the frozen Core and Frames sources.
    body = "".join(internal(p) for p in deps) + "".join(line for line in text if not line.startswith("from "))
    if name == "directory":
        subprocess.run([sys.executable, root.parent/"oracle/base/shape.py", root.parent], check=True)
        data = Path("data_shape.lsrk").read_text().replace("@export_abi\n","")
        body = data.replace("pub fn ","fn ").replace("pub record ","record ") + body
    if name == "pending":
        from base.breaks_provider import source
        body = source(root.parent).replace("pub fn ","fn ").replace("pub record ","record ") + body
    Path(path.name).write_text(body)
    subprocess.run([os.environ["LASER"],"build",path.name,"--owner",owner,"--lean","--release",
                    "--emit-abi",name+"-abi","--static-lib","lib"+name+".a"], check=True)

build("layer","GcViewsLayer")
build("snapshot","GcViewsSnapshot")
build("scene","GcViewsScene")
build("directory","GcViewsDirectory")
build("pending","GcViewsPending")
build("reading","GcViewsReading")
