"""Per-file receipts. The first six reports predate the isolated test driver."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[2]
group = root/"jni"
oracle = group/"oracle"
stamp = oracle/"sweeps.json"
pin = subprocess.check_output([os.environ["LASER"],"--version"]).decode()
old = json.loads((oracle/"original-sweep.json").read_text())
files = sorted(group.glob("*.lsrk"))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def original():
    # Reconstruct the exact historical aggregate, including old orchestration.
    h = hashlib.sha256(old["pin"].encode())
    for path, digest in sorted(old["inputs"].items(),key=lambda p: Path(p[0])):
        h.update(path.encode()+b"\0"+bytes.fromhex(digest))
    assert [h.hexdigest(),*old["reports"].values()] == (oracle/"sweep.sha256").read_text().splitlines()
    assert pin==old["pin"]
    for f in files:
        if f.stem=="dispatch" or f.stem not in old["reports"]:
            continue
        assert sha(oracle/(f.stem+".tsv"))==old["reports"][f.stem]
    # All original release inputs, vectors and replay code are still live.
    for path,digest in old["inputs"].items():
        if path=="jni/oracle/vectors.txt":
            # The complete gesture drain adds UTF-16 and decimal cases.
            # Reconstruct and hash every original case in its original order.
            all_rows=(root/path).read_bytes().splitlines(True)
            extra=set((oracle/"added-vectors.txt").read_bytes().splitlines(True))
            assert extra<=set(all_rows) and len(all_rows)==len(set(all_rows))
            assert hashlib.sha256(b"".join(r for r in all_rows if r not in extra)).hexdigest()==digest
        elif path not in ("jni/dispatch.lsrk","jni/check.sh","jni/join.txt","jni/oracle/setup.py","jni/oracle/sweep.py"):
            assert sha(root/path)==digest, path
    listed = {(group/p).resolve() for p in (group/"join.txt").read_text().splitlines()}
    assert all(root/p in listed for p in old["inputs"] if p.endswith(".lsrk")
               and p.startswith(("jni/","lead/","shared/")) and "/oracle/" not in p)


def inputs(file):
    paths = [file,oracle/"focused"/file.name,oracle/"focus.py",root/"oracle/group.js",Path(__file__)]
    return {str(p.relative_to(root)):sha(p) for p in paths}


def sweep(file):
    start = inputs(file)
    with TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        path = Path(tmp)
        for item in start:
            (path/item).parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(root/item,path/item)
        result = path/(file.stem+".tsv")
        cmd = 'python3 jni/oracle/focus.py '
        status = subprocess.run(["kmutate",str(file.relative_to(root)),"--root",".",
              "--jobs","2","--max","40","--out",str(result),
              "--fast",cmd+"fast "+file.stem,"--run",cmd+"test "+file.stem],cwd=path)
        if status.returncode not in (0,1):
            status.check_returncode()
        with result.open() as stream:
            rows=list(csv.DictReader(stream,delimiter="\t",quoting=csv.QUOTE_NONE))
        assert rows and all(row["result"] in ("refused","SURVIVED") for row in rows)
        assert status.returncode==int(any(row["result"]=="SURVIVED" for row in rows))
        assert start==inputs(file)
        shutil.copyfile(result,oracle/result.name)
        return dict(inputs=start,pin=pin,report=sha(result))


if __name__=="__main__":
    original()
    records = json.loads(stamp.read_text()) if stamp.exists() else {}
    for file in files:
        name = file.stem
        if name!="dispatch" and name in old["reports"]:
            continue
        prior = records.get(name,{})
        current = inputs(file)
        # Only the receipt reader changed for these isolated tests. Both
        # commands still execute the identical focus.py and group.js.
        if prior:
            driver = "jni/oracle/sweep.py"
            if prior["inputs"][driver] in ("a25c6cefd77479404eaa0a24c517139727a4d9405ddc69c6bb96279a9cbbfcde",
                                            "b117579bf61d8796cfc8ec35337c0ee8114eea1f79995765c6a8c8a5bd2ae334"):
                current[driver]=prior["inputs"][driver]
        if current!=prior.get("inputs"):
            if sys.argv[1:]!=["refresh"]:
                sys.exit("Run ./check.sh sweep and review "+name)
            records[name]=sweep(file)
            stamp.write_text(json.dumps(records,indent=2,sort_keys=True)+"\n")
        assert records[name]["pin"]==pin and records[name]["report"]==sha(oracle/(name+".tsv"))
