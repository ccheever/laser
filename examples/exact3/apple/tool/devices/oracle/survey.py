"""Run from the isolated copy created by kmutate, with private scratch."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def trial():
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
        os.environ["TMPDIR"]=folder
        import check
        check.main_source = check.join()
        tests=Path("assertions.txt").read_text()
        (check.work/"survey.lsrk").write_text(check.main_source + tests)
        check.run([check.laser,"build","survey.lsrk","--dev","--lean","--target=wasm32","-o","tests.wasm"])
        check.run(["node",str(Path("oracle/wasm.js").resolve()),str(tests.count("pub fn test_"))])


def survey(work, tests):
    results={}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        clone=Path(tmp)/"devices"
        shutil.copytree(".",clone)
        shutil.copyfile("../types.lsrk",clone/"types.lsrk")
        (clone/"assertions.txt").write_text(tests)
        for path in Path("order").read_text().splitlines():
            log=work/(path+".tsv")
            command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/survey.py'
            p=subprocess.run(["kmutate",path,"--run",command,"--root",".","--max","4","--jobs","1",
                              "--seed","1","--out",str(log)],cwd=clone)
            if p.returncode>1: raise RuntimeError(path)
            rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
            results[path]=rows
    return results


if __name__=="__main__":
    trial()
