"""Single build order for the standalone and differential builds."""
from pathlib import Path


def sources(names):
    return "\n".join(Path(f+".lsrk").read_text() for f in names)+"\n"


def source_code():
    return "\n".join(Path(f).read_text() for f in Path("oracle/order").read_text().split())+"\n"


def admission_code():
    return "\n".join(Path(f).read_text() for f in Path("oracle/admission.order").read_text().split())+"\n"


def packed_queue():
    # The two storage implementations agree on all nine primitive
    # operations. Only their storage types differ at the call sites.
    algorithm=sources(["queue"]).replace("Arena[ChNode]","Slice[u32]").replace("Arena[ChWord]","Slice[u64]")
    return sources(["types","price","packed"])+algorithm+sources(["session"])


def worker_code(root="slab"):
    return packed_queue()+sources(["lib",root,"wasm","backend","turn","carrier","combined"])


def linked(root):
    return worker_code(root)+source_code()+sources(["link","payload"])
