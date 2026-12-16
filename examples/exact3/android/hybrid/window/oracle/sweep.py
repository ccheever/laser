"""Use the same freestanding replay as the parent group audit."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
group = root / "window"
for stem in sys.argv[1:]:
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as d:
        box = Path(d)
        shutil.copytree(group, box/"window", ignore=shutil.ignore_patterns("vendor"))
        for path in list((root/"oracle").glob("*.*")) + [
                root/"vendor/scene/bytes.lsrk", root/"vendor/model/tags.lsrk",
                root/"vendor/location/store.lsrk", root/"vendor/location/study.lsrk",
                root/"shared/oracle/labels.py",
                *[root/"shared"/(name+suffix+".lsrk")
                  for name in ("hook","appslot","error","paragraph","envguard","wakebox") for suffix in ("","_api")]]:
            dest=box/path.relative_to(root)
            dest.parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(path,dest)
        for name in ("GROUPS.tsv", "types.lsrk"):
            shutil.copyfile(root/name, box/name)
        out = group/"oracle"/(stem+".tsv")
        cmd = 'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./window/check.sh mutant'
        fast = "python3 window/oracle/quick.py" if stem=="lifetime" else cmd
        if fast==cmd:
            cmd=cmd.replace("mutant","replay")
        trial=box/(stem+".tsv")
        r = subprocess.run(["kmutate", "window/"+stem+".lsrk", "--root", ".",
                            "--fast", fast, "--run", fast+" && "+cmd,
                            "--jobs", "2", "--max", "40", "--out", trial], cwd=box)
        if r.returncode not in (0, 1) or not trial.is_file():
            raise SystemExit(r.returncode or 1)
        rows=trial.read_text().splitlines()[1:]
        assert 0<len(rows)<=40 and r.returncode==int(any("SURVIVED" in t for t in rows))
        shutil.copyfile(trial,out)
