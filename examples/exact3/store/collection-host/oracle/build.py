"""Produce K libraries from a checkout without reading the Rust tree."""
from pathlib import Path
import os
import subprocess
import sys
from audit import audit


def sources(names):
    return "\n".join(Path(f+".lsrk").read_text() for f in names)+"\n"


def source_code():
    return "\n".join(Path(f).read_text() for f in Path("oracle/order").read_text().split())+"\n"


def admission_code():
    return "\n".join(Path(f).read_text() for f in Path("oracle/admission.order").read_text().split())+"\n"


def build(d):
    d.mkdir(parents=True,exist_ok=True)
    gate=d/"gate.lsrk"
    gate.write_text(audit(admission_code()+Path("oracle/admission.lsrk").read_text()))
    subprocess.run([os.environ["LASER"],"test",gate],check=True)
    for name,code in [
        ("admission",admission_code()),
        ("queue",sources(["types","price","native_store","queue","owner"])),
        ("worker",worker_code()),
        ("source",source_code()),
    ]:
        src=d/(name+".lsrk")
        src.write_text(audit(code))
        base=[os.environ["LASER"],"build",src,"--release","--lean"]
        args=["--owner","ChQueue"] if name=="queue" else []
        subprocess.run([*base,*args,"--emit-abi",d/name,"--static-lib",d/("lib"+name+".a")],check=True)
        if name not in ("queue","admission"):
            subprocess.run([*base,"--target=wasm32","-o",d/(name+".wasm")],check=True)


    for name in ("canonical","slab"):
        src=d/(name+".lsrk")
        src.write_text(audit(linked(name)))
        subprocess.run([os.environ["LASER"],"build",src,"--target=wasm32","--lean","--release","-o",d/(name+".wasm")],check=True)


def packed_queue():
    # The two storage implementations agree on all nine primitive
    # operations. Only their storage types differ at the call sites.
    algorithm=sources(["queue"]).replace("Arena[ChNode]","Slice[u32]").replace("Arena[ChWord]","Slice[u64]")
    return sources(["types","price","packed"])+algorithm+sources(["session"])

def worker_code(root="slab"):
    return packed_queue()+sources(["lib",root,"wasm","backend","turn","carrier"])


def linked(root):
    return worker_code(root)+source_code()+sources(["link"])


if __name__=="__main__":
    build(Path(sys.argv[1]))
