import os, shutil, subprocess
from pathlib import Path

def measure(crate, tree, scratch):
    path=crate/"src/bin/ostbench.rs"
    path.parent.mkdir(exist_ok=True)
    shutil.copyfile("oracle/bench.rs",path)
    os.environ["OST_BINDINGS"]=str(scratch/"ost.rs")
    try:
        subprocess.run(["cargo","rustc","--locked","--offline","--release","-p","exact-origin-start",
                        "--bin","ostbench","--","-L","native="+str(scratch),"-l","static=ost"],cwd=tree,check=True)
        output=subprocess.check_output([Path(os.environ["CARGO_TARGET_DIR"])/"release/ostbench"],text=True)
        print(output)
        Path("oracle/baseline.csv").write_text(output)
    finally:
        path.unlink()
