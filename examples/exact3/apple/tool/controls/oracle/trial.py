"""Run just the immutable test vectors with kmutate's private K copy."""
import os
from pathlib import Path
import subprocess
import sys


def main(name):
    source = Path(name + ".lsrk").read_text()
    imports, body = source.split("\n\n", 1)
    unit = imports + "\n" + Path("dependencies.txt").read_text() + body
    unit += "\n" + Path("assertions.txt").read_text()
    Path("trial.lsrk").write_text(unit)
    subprocess.run([os.environ["LASER"], "build", "trial.lsrk", "--dev", "--lean",
                    "--target=wasm32", "-o", "trial.wasm"], check=True)
    subprocess.run(["node", "wasm.js", "trial.wasm", str(unit.count("pub fn test_at_"))], check=True)


if __name__ == "__main__":
    main(sys.argv[1])
