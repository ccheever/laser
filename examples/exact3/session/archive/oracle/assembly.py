"""Resolve the published session modules once for builds and replay."""
import os, re, shutil
from pathlib import Path

types = Path(os.getenv("SES_TYPES","../types.lsrk")).resolve()
shared = Path(os.getenv("SES_SHARED",types.parent/"shared"))
if not shared.is_dir():
    # The lead's isolated group runner links the published base beside
    # the scratch session. Use only its matching session checkout.
    sibling = Path("../../base").resolve().parent/"session"
    assert (sibling/"types.lsrk").read_bytes()==types.read_bytes()
    shared = sibling/"shared"
providers=[types]+[shared/name for name in ("source_path.lsrk","spill_handle.lsrk","borrows.lsrk","abandoned.lsrk")]
files=[Path(name) for name in (Path("base.order").read_text()+Path("sources.order").read_text()).split()]

def bodies(paths):
    return "".join(re.sub("^from .*\n","",f.read_text(),flags=re.M)+"\n" for f in paths)

def join():
    # Pilot and the large Wasm replay use one source. Borrowed arenas
    # across Wasm modules exclude linker flags for the large test stack.
    return bodies(providers+files).replace("pub fn ses_pages_", "fn ses_pages_")

def library(dest):
    symbols={p.name:[] for p in providers}
    for path in files:
        for provider,names in re.findall(r'^from "([^"]+)" import (.+)$',path.read_text(),re.M):
            name=Path(provider).name
            if name in symbols:
                for symbol in names.split(","):
                    if symbol.strip() not in symbols[name]:
                        symbols[name].append(symbol.strip())
    for path in providers:
        shutil.copyfile(path,dest/path.name)
    return "".join(f'from "{file}" import {", ".join(names)}\n' for file,names in symbols.items())+bodies(files)
