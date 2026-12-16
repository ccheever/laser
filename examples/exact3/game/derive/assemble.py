"""Materialize the sibling modules for an independent K build."""
from pathlib import Path
import shutil,sys
root=Path(__file__).resolve().parent
def join(dest, full=True):
    if full:
        for name in ("records", "shapes", "values"):
            shutil.copyfile(root/f"vendor/{name}.lsrk", dest/f"{name}.lsrk")
        with (dest/"shapes.lsrk").open("a") as f:
            f.write((root/"evolve.lsrk").read_text())
    shutil.copyfile(root/"types.lsrk",dest/"types.lsrk")
    shutil.copyfile(root/"calls.lsrk",dest/"calls.lsrk")
    parts=["imports"] if full else []
    parts+=["vendor/types","vendor/digest","list","data","attributes","assets","development"]
    if full: parts+=["codec"]
    parts+=["dispatch","bindings"]
    src="".join((root/f"{p}.lsrk").read_text() for p in parts)
    names="GdrDeadline, GdrField, GdrLayout, GdrEntry, GdrComponent, GdrAsset, GdrAbout, GdrCall, GdrSlot, GdrPath, GdrBinding"
    if full: names+=", GdrValue, GdrResult"
    src='from "types.lsrk" import '+names+'\nfrom "calls.lsrk" import gdr_resolve_slot, gdr_fill_calls\n'+src
    base=(root/"vendor/base/text.lsrk").read_text()
    return src+base[base.index("@export_abi\npub fn base_scalar"):base.index("\n\n",base.index("pub fn base_validate"))]+"\nfn gd_utf8(src: Slice[u8]) -> bool:\n\treturn base_validate(src)==as_u64(src.len)\n"
if __name__=="__main__":
    dest=Path(sys.argv[1])
    dest.mkdir(exist_ok=True,parents=True)
    (dest/"derive.lsrk").write_text(join(dest))
