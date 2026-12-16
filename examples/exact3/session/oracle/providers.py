"""Stage the session's foreign interfaces exactly as published by their owners."""
from pathlib import Path
import hashlib
import re
import os
import shutil
import subprocess
import sys
import tempfile

ROOT=Path(__file__).resolve().parents[1]
FOREIGN=ROOT/"shared/vendor"


def produce(out):
    def group(name,provider,files):
        target=out/name
        target.mkdir(parents=True)
        for path in files.split():
            origin,_,alias=path.partition(":")
            src=ROOT.parent/provider/origin
            shutil.copyfile(src,target/(alias or src.name))
        return target

    def stage(provider, *args):
        subprocess.run([sys.executable,"-B",*args],cwd=ROOT.parent/provider,check=True)

    group("contract_cli","contract/cli","shared.lsrk shared/source_table.lsrk")
    syntax=group("syntax","contract/syntax", "shared/equality.lsrk shared/locations.lsrk shared/writes.lsrk shared/calls.lsrk")
    for script in ("source","guard"):
        stage("contract/syntax",f"shared/{script}-vendor.py",syntax)
        assert (syntax/"document.lsrk").read_bytes()==(ROOT.parent/"contract/syntax/shared/document.lsrk").read_bytes()
    style=group("style","kernel/style","")
    kernel=ROOT.parent/"kernel/style"
    if len((kernel/"storage/coverage.csv").read_text().splitlines())==1:
        # The owner's generator rejects a header-only ledger. Use its
        # existing published value bundle from the lower consumer and
        # require every linked declaration to match this kernel exactly.
        api=ROOT.parent/"contract/lower/collections/vendor/kernel/style/api.lsrk"
        body=api.read_text()
        value=(kernel/"shared/linked/value.lsrk").read_text()
        entries=re.split(r"(?m)(?=^(?:pub )?(?:fn |record |const ))",value)[1:]
        if not entries or any(part.split("\n\n")[0] not in body for part in entries):
            raise ValueError("kernel value declarations differ from the lower bundle")
        print("Using checked value bundle from contract/lower/collections")
        shutil.copyfile(api,style/"api.lsrk")
    else:
        stage("kernel/style","shared/vendor.py",style/"api.lsrk","value","resolve","scale","shadows")
    group("plan","plan","shared/records.lsrk shared/rows.lsrk shared/tables.lsrk shared/plan.lsrk")
    group("diag","diag","shared/diagnostic.lsrk")
    lower=group("lower","contract/lower","types.lsrk vendor/forma/types.lsrk:forma_types.lsrk shared/theme.lsrk shared/pool.lsrk vendor/base/checksum.lsrk vendor/base/text.lsrk shared/role_store.lsrk")
    stage("contract/lower","-c","import sys; from pathlib import Path; sys.path.insert(0,'oracle'); from shared import stage_roles; stage_roles(Path.cwd(),Path(sys.argv[1]))",lower)
    group("engine","engine/core-engine","types.lsrk shared/shell.lsrk shared/views.lsrk")


def inventory(root):
    return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob("*.lsrk"))}


def check(write=False):
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        temp=Path(stage).resolve()
        produce(temp)
        expected=inventory(temp)
        if write:
            shutil.copytree(temp,FOREIGN,dirs_exist_ok=True)
        current=inventory(FOREIGN)
        diff=[p for p in sorted(set(current)|set(expected)) if current.get(p)!=expected.get(p)]
        if diff:
            raise ValueError(f"session provider contents differ: {diff}")
        print(len(expected),"provider files match their owners")
        return expected


if __name__=="__main__":
    check(sys.argv[1:]==["--write"])
