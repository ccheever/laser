"""Stage a sibling package for K consumers, using the actual parser."""
from pathlib import Path
import shutil
import sys
import production


def stage(dst, tests=False):
    dst.mkdir(exist_ok=True, parents=True)
    for path in Path("shared").glob("*.lsrk"):
        if tests or not path.name.startswith("test_"):
            shutil.copyfile(path, dst / path.name)
    (dst / "forma_parser.lsrk").write_text(production.library())


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("run from forma as python3 oracle/vendor.py <destination>")
    stage(Path(sys.argv[1]))
