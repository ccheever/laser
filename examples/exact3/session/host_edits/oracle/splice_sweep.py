"""Exercise actual editing functions in the copy that kmutate changes."""
from pathlib import Path
import os
import shutil
from mutate import sweep
from vectors import vectors

target=Path(os.environ["CARGO_TARGET_DIR"])
dest=target/"sweep_splice"
dest.mkdir(exist_ok=True)
for name in ("text","digest"):
    shutil.copyfile(Path("vendor/base",name+".lsrk"),dest/(name+".lsrk"))
shutil.copyfile("splice.lsrk",dest/"splice.lsrk")
(dest/"editing.lsrk").write_text('from "text.lsrk" import base_validate, base_whitespace, base_scalar\n'+Path("../editing/lines.lsrk").read_text())
tests="".join("pub fn "+chunk for chunk in vectors().split("pub fn ") if chunk.startswith("test_ses_host_image_"))
assert tests
cases=Path("oracle/private.lsrk").read_text()
(dest/"tests").write_text("\n"+tests+cases[cases.index("pub fn test_ses_host_splice_edges"):])
sweep('splice',dest,wasm=True)
