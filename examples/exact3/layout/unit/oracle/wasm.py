"""Specialize only the K storage declarations for freestanding Wasm."""
import pathlib
import os

d = pathlib.Path(os.environ["OUT_DIR"])
source = (d/"check.lsrk").read_text()
for name,ty in [("sizes","i32"),("state","u8")]:
    old = f"var {name}: Arena[{ty}]=arena_new(0)\n\tif not {name}.fill(n,0): return LU_NO_SPACE"
    assert source.count(old) == (2 if name=="sizes" else 1)
    source = source.replace(old,f"if n>4096: return LU_NO_SPACE\n\tvar {name}: FixedArray[{ty},4096]=fixed_new()")
(d/"wasm.lsrk").write_text(source.replace("fn test_lu_", "@export_abi\nfn test_lu_"))
