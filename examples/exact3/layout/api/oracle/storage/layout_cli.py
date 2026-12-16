"""Generate the CLI's stock measurements and absolute placement order."""
import json
import os
from pathlib import Path
import subprocess


def stock():
    out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    src=Path(__file__).with_suffix(".rs").resolve()
    crates=["exact-layout","exact-layout-block","exact-layout-flex","exact-layout-grid"]
    artifacts=subprocess.check_output(["cargo","build","--offline","--locked","--lib","--message-format=json",
                                       *[s for name in crates for s in ("-p",name)]],
                                      cwd=os.environ["RUST_TREE"],text=True)
    libs={a["target"]["name"]:Path(f) for a in map(json.loads,artifacts.splitlines())
          if a["reason"]=="compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    args=sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})
    for name in crates:
        c=name.replace("-","_")
        args.extend(["--extern",f"{c}={libs[c]}"])
    subprocess.run(["rustc","--edition=2024",*args,src,"-o",out/"layout_cli"],cwd=os.environ["RUST_TREE"],check=True)
    return subprocess.check_output([out/"layout_cli"],text=True)


if __name__=="__main__":
    print(stock(),end="")
