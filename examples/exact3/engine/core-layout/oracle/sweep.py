"""Check every implementation file against the reviewed equivalences."""
from collections import Counter
import csv
import hashlib
import audit
import json
import re
import os
from pathlib import Path
import subprocess
import shutil
from functools import lru_cache


def key(row):
    return tuple(row[x] for x in ('file', 'line', 'was', 'became'))


@lru_cache(maxsize=1)
def common_inputs():
    h = hashlib.sha256()
    h.update(os.environ["K_PIN"].encode())
    for exe in [os.environ["LASER"],os.environ["LASER_LEAN_CHECK"],"kmutate","node"]:
        h.update(hashlib.sha256(Path(shutil.which(exe)).read_bytes()).digest())
    files = [Path("oracle")/name for name in ("audit.py","audit.sh","wasm.cjs","vectors.txt")]
    for path in files + sorted(p for p in Path("vendor").rglob("*") if p.is_file()):
        h.update(str(path).encode()+b"\0"+hashlib.sha256(path.read_bytes()).digest())
    return h.digest()


def signature(file):
    # Include the exact tests, helper bodies and vectors used by the copied
    # implementation. Include the source itself even when the join strips imports.
    inputs = [Path(file).read_bytes(), audit.suite(file[:-5]).encode(),
              common_inputs()]
    return hashlib.sha256(b"\0".join(inputs)).hexdigest()


def sweep():
    files = [str(p) for pat in ("*.lsrk", "leaf/*.lsrk") for p in sorted(Path(".").glob(pat))
             if p.name not in ("types.lsrk","line_types.lsrk","size_types.lsrk","section_types.lsrk")]
    out = Path(os.environ["CARGO_TARGET_DIR"]).parent/"audit"
    commands = []
    earlier = []
    results = {}
    cache_file = Path("oracle/sweeps.json")
    # Only a verified log in this checkout's scratch directory can save work.
    # A clean checkout always runs the faults. Committed counts are output only.
    work = Path(os.environ["work"])
    scratch = work/"sweeps"/hashlib.sha256(bytes(Path.cwd())).hexdigest()
    scratch.mkdir(parents=True, exist_ok=True)
    resume = os.environ.get("CL_RESUME", "1")=="1"
    receipts = {}
    pins = {}
    reused = []
    with open("mutation-survivors.tsv") as src:
        reviewed = list(csv.DictReader(src, delimiter="\t"))
        expected = Counter(key(r) for r in reviewed if r['reason'])
        # The independently supplied F11 is exercised separately in check.py.
        f11 = [key(r) for r in reviewed if r["reason"].startswith("F11 ")]
        assert f11 == [("text_edit.lsrk","27","*%","*")]
        n11 = [key(r) for r in reviewed if r["reason"].startswith("N11 ")]
        assert n11 == [("leaf/reservation.lsrk","167","<","<=")]
        expected.subtract(f11+n11)
        expected = +expected
    actual = Counter()
    for file in files:
        path = out/(file[:-5].replace("/", "_")+".tsv")
        limit = 40
        digest = signature(file)
        local = scratch/(path.stem+".json")
        saved = json.loads(local.read_text()) if resume and local.exists() else None
        command=f"MAX_FAULTS={limit} ./oracle/audit.sh {file}"
        continuing=(saved and path.exists() and saved["sha256"]==digest
                    and saved["pin"]==os.environ["K_PIN"])
        if continuing:
            # Even local continuation rechecks the original fault log.
            attempted=sum(saved["counts"].values())
            assert 0<attempted<=limit
            earlier.append(command)
            reused.append(file)
        else:
            commands.append(command)
            path.unlink(missing_ok=True)
            # kmutate returns nonzero for a survivor. Check the full TSV below.
            # Leave two slots for Cargo and one for targeted tests while both run.
            busy = not (work/"integration.json").exists() and not (work/"hand.done").exists()
            jobs = max(1, min(1 if busy else 2, int(os.environ.get("CL_SWEEP_JOBS",2))))
            p=subprocess.run(["./oracle/audit.sh", file],env=dict(os.environ,MAX_FAULTS=str(limit),
                AUDIT_JOBS=str(jobs)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            print(p.stdout,flush=True)
            possible,attempted=map(int,re.search(r"(\d+) possible faults, trying (\d+)",p.stdout).groups())
            assert attempted==min(possible,limit) and attempted>0
        with path.open() as src:
            rows = list(csv.DictReader(src,delimiter="\t"))
        counts = Counter(row["result"] for row in rows)
        assert set(counts) <= {"refused","SURVIVED"}, (file, counts)
        assert len(rows)==attempted, file
        for row in rows:
            assert row["file"]==file and Path(file).read_text().splitlines()[int(row["line"])-1].strip()==row["source"]
            if row["result"] == "SURVIVED":
                actual[key(row)]+=1
        results[file] = counts
        pins[file] = os.environ["K_PIN"]
        receipts[file] = dict(sha256=digest, pin=pins[file], counts=counts,
                              survivors=[key(row) for row in rows if row["result"]=="SURVIVED"])
        if continuing:
            assert json.loads(json.dumps(receipts[file]))==saved, file
            print("resumed",file,counts,flush=True)
        else:
            assert p.returncode==int(bool(counts["SURVIVED"])), (file,p.returncode)
            local.write_text(json.dumps(receipts[file]))
    assert actual==expected, (actual-expected, expected-actual)
    cache_file.write_text(json.dumps(receipts,indent=2,sort_keys=True)+"\n")
    return dict(commands=commands,earlier_commands=earlier,counts=results,pins=pins,reused=reused,
                equivalent=sum(actual.values()))


if __name__ == "__main__":
    result=sweep()
    path=Path(os.environ["work"])/"sweep.json"
    path.write_text(json.dumps(result,indent=2)+"\n")
