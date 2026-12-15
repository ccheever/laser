"""Use the built snapshot TOML library, with the owner's Cargo.lock."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

source, run = (Path(arg).resolve() for arg in sys.argv[1:])
manifest=source/"oracle/Cargo.toml"
if 'name = "scale"' not in manifest.read_text():
    with manifest.open("a") as f:
        f.write('\n[[bin]]\nname = "scale"\npath = "scale.rs"\n')
shutil.copyfile("oracle/toml_scale.rs",source/"oracle/scale.rs")
os.environ["BINDINGS"]=str(run/"reader.rs")
subprocess.run(["cargo","rustc","--manifest-path",manifest,"--bin","scale","--offline","--locked",
                "--release","--","-Lnative="+str(run),"-lstatic=reader"],check=True)
subprocess.run([Path(os.environ["CARGO_TARGET_DIR"])/"release/scale"],check=True)
