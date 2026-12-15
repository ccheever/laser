"""Call the same record-slice ABI with generated source insertions and replacements."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile


def sample(dest,run):
    for f in ("source_path.lsrk","source_index.lsrk"):
        shutil.copyfile(Path("../shared",f),dest/f)
    shutil.copyfile("paths.lsrk",dest/"paths.lsrk")
    shutil.copyfile("oracle/path_probe.rs",dest/"path_probe.rs")
    run(os.environ["LASER"],"build",dest/"paths.lsrk","--release","--lean","--emit-abi",dest,
        "--static-lib",dest/"libpaths.a")
    run("rustc","--edition=2021","-O",dest/"path_probe.rs",f"-Lnative={dest}","-lstatic=paths","-o",dest/"path_probe")
    n=int(run(dest/"path_probe"))
    assert n==10000
    print(n,"source index operations matched Rust",flush=True)
    return n


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        sample(Path(d),lambda *args:subprocess.check_output(args))
