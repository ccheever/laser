"""Run from the isolated copy created by kmutate, with private scratch."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import json
import tempfile


SAMPLE=8

def trial():
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
        os.environ["TMPDIR"]=folder
        import check
        source = check.join()
        vectors=list(map(json.loads,open("oracle/vectors.jsonl")))
        tests=check.replay(vectors).replace("pub fn test_","@export_abi\npub fn test_")
        (check.work/"survey.lsrk").write_text(source + tests)
        check.run([check.laser,"build","survey.lsrk","--dev","--lean","--target=wasm32","-o","tests.wasm"])
        check.run(["node",str(Path("oracle/wasm.js").resolve()),str(tests.count("pub fn test_"))])


def survey(work, paths):
    results={}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        clone=Path(tmp)/"devices"
        shutil.copytree(".",clone)
        shutil.copyfile("../types.lsrk",clone/"types.lsrk")
        import check
        (clone/"shared").mkdir()
        joined="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
        for name, source in check.publications(joined).items():
            shutil.copyfile(source,clone/"shared"/name)
        for path in paths:
            log=work/(path.replace("/","-")+".tsv")
            command='if [ -n "${CHECK_SHELL_INIT:-}" ]; then . "$CHECK_SHELL_INIT"; fi; python3 -B oracle/survey.py'
            p=subprocess.run(["kmutate",path,"--run",command,"--root",".","--max",str(SAMPLE),"--timeout","300","--jobs","1",
                              "--seed","1","--out",str(log)],cwd=clone)
            if p.returncode>1: raise RuntimeError(path)
            rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
            results[path]=rows
    return results


if __name__=="__main__":
    trial()
