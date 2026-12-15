"""Produce K libraries from a checkout without reading the Rust tree."""
from pathlib import Path
import os
import subprocess
import sys


def sources(names):
    return "\n".join(Path(f+".lsrk").read_text() for f in names)+"\n"


def source_code():
    return "\n".join(Path(f).read_text() for f in Path("oracle/order").read_text().split())+"\n"


def build(d):
    d.mkdir(parents=True,exist_ok=True)
    for name,code in [
        ("queue",sources(["types","price","queue","owner"])),
        ("worker",sources(["lib","slab","wasm","backend"])),
        ("source",source_code()),
    ]:
        src=d/(name+".lsrk")
        src.write_text(code)
        base=[os.environ["LASER"],"build",src,"--release","--lean"]
        args=["--owner","ChQueue"] if name=="queue" else []
        subprocess.run([*base,*args,"--emit-abi",d/name,"--static-lib",d/("lib"+name+".a")],check=True)
        if name!="queue":
            subprocess.run([*base,"--target=wasm32","-o",d/(name+".wasm")],check=True)


if __name__=="__main__":
    build(Path(sys.argv[1]))
