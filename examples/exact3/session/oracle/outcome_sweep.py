"""Refuse altered outcome owners with the focused Wasm stage first."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

LEDGER=Path("shared/mutations/cli_outcome.tsv")
RECEIPT=Path("oracle/outcome_sweep.json")
SOURCES=[Path(p) for p in ("shared/cli_outcome.lsrk","shared/tests/cli_outcome.lsrk","types.lsrk",
        "shared/check.sh","shared/check.py","checks/environment.sh","checks/oracle/wasm.js",
        "oracle/replay_result.py")]+sorted(Path("cli/vendor/base").glob("*.lsrk"))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs():
    return dict(compiler_pin=os.environ["K_PIN"],inputs={str(f):digest(f) for f in SOURCES})


def verify():
    receipt=json.loads(RECEIPT.read_text())
    assert receipt==dict(inputs(),sample=digest(LEDGER)), "stale outcome sweep"


def run():
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        root=Path(stage).resolve()
        for f in SOURCES:
            (root/f).parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(f,root/f)
        (root/"shared/check.sh").chmod(0o755)
        fast='./shared/check.sh fast cli_outcome'
        full=fast+' && ./shared/check.sh one cli_outcome'
        dst=root.parent/(root.name+".tsv")
        trial=subprocess.run(["kmutate","shared/cli_outcome.lsrk","--root",".","--max","40","--jobs","2",
                        "--fast",fast,"--run",full,"--out",str(dst)],cwd=root)
        if trial.returncode not in (0,1):
            trial.check_returncode()
        with dst.open() as f:
            sample=list(csv.DictReader(f,delimiter="\t"))
        assert len(sample)==40 and all(row["result"] in ("refused","SURVIVED") for row in sample)
        assert (trial.returncode==1)==any(row["result"]=="SURVIVED" for row in sample)
        shutil.copyfile(dst,LEDGER)
        dst.unlink()
        RECEIPT.write_text(json.dumps(dict(inputs(),sample=digest(LEDGER)),indent=2)+"\n")
    verify()


if __name__=="__main__":
    if sys.argv[1:]==["--run"]:
        run()
    else:
        verify()
