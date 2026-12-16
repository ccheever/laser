"""Run after ./check.sh build with RUST_TREE and CARGO_TARGET_DIR set."""
import os
from pathlib import Path
import shutil
import subprocess

here=Path(__file__).resolve().parent
work=Path(os.environ["CARGO_TARGET_DIR"])/"android_hybrid/groups/jni"
adapter=(here/"adapter/convert.rs").read_text()
original=(Path(os.environ["RUST_TREE"])/"android/hybrid/src/jni.rs").read_text()
line=next(l for l in original.splitlines() if "let units: Vec<u16> =" in l)
samples=next(l for l in (here/"native.rs").read_text().splitlines() if "let inputs =" in l)
code=adapter[adapter.index("fn chunks"):adapter.index("pub(crate) fn safe")]
code+="fn original(s:&str)->Vec<u16>{"+line+"units}\n"
code+=samples.replace("let inputs =", "const INPUTS:[&str;4]=")
(work/"conversions.rs").write_text(code)
shutil.copyfile(here/"memory.rs",work/"memory.rs")
subprocess.run(["rustc","--edition=2021","-O","memory.rs","-L",".","-lstatic=fields"],cwd=work,check=True)
print("arm units allocation_calls requested_bytes peak_live_bytes",flush=True)
subprocess.run([str(work.resolve()/"memory")],cwd=work,check=True)
