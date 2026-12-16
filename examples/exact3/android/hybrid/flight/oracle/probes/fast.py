from pathlib import Path
import os
import subprocess
import sys

base = Path(__file__).resolve().parent


def fixed(name, work):
    src = (base / "assistive.lsrk").read_text()
    if name == "paint":
        src += "\n" + (base / "paint.lsrk").read_text()
    src += "\n" + (base / (name+".fixed")).read_text()
    count = src.count("@export_abi\npub fn test_ah_")
    assert count > 0
    (work / "fixed.lsrk").write_text(src)
    subprocess.run([os.environ["LASER"], "build", "fixed.lsrk", "--release", "--lean",
                    "--target=wasm32", "-o", "fixed.wasm"], cwd=work,
                   stdout=subprocess.DEVNULL, check=True)
    subprocess.run(["node", str(base / "fixed.js"), str(count)], cwd=work, check=True)
    return count


if __name__ == "__main__":
    fixed(sys.argv[1], base)
