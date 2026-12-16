"""Sample only a changed shared K module, using its exact sibling graph."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
from seams import api_files, paths
from workspace import HERE, OUT


def audit(name):
    module = Path("shared", name+".lsrk")
    assert module in paths() or name=="provider"
    # Avoid copying the entire set of unrelated group vectors per mutant.
    root = OUT / ("sample-"+name)
    root.mkdir(exist_ok=True)
    for path in (module, module.with_suffix(".mjs"), Path("shared/test_"+name+".lsrk"),
                 Path("shared.lsrk"), Path("oracle/seams.py"), Path("oracle/workspace.py"), *api_files(name)):
        (root/path).parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(HERE/path, root/path)
    result = OUT / ("shared-"+name+".tsv")
    result.unlink(missing_ok=True)
    cmd = "python3 -B oracle/seams.py "+name+" --mutant"
    if os.environ.get("LANE_ROOT"):
        cmd = '. "$LANE_ROOT/lane-env.sh" && '+cmd
    proc = subprocess.run(["kmutate", module, "--root", ".", "--run", cmd,
                           "--jobs", "2", "--max", "40", "--seed", "1", "--out", result], cwd=root)
    assert proc.returncode in (0,1) and result.is_file()
    with result.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert 0 < len(rows) <= 40
    lines = module.read_text().splitlines()
    for row in rows:
        assert row["file"] == str(module)
        assert lines[int(row["line"])-1].strip().startswith(row["source"])
        assert row["result"] in ("SURVIVED", "refused")
        if row["result"] == "SURVIVED":
            print(row)
    print(len(rows), "seeded,", sum(r["result"]=="refused" for r in rows), "refused")


if __name__ == "__main__":
    audit(sys.argv[1])
