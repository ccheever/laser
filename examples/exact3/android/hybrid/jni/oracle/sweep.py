"""Check the mechanical sample against the actual release and replay inputs."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[2]
group = root / "jni"
oracle = group / "oracle"
stamp = oracle / "sweep.sha256"
files = sorted(group.glob("*.lsrk"))


def inputs():
    digest = hashlib.sha256()
    digest.update(subprocess.check_output([os.environ["LASER"], "--version"]))
    paths = [root / name for name in ("types.lsrk", "vendor/base/text.lsrk",
             "vendor/scene/bytes.lsrk","oracle/group.py","oracle/group.lsrk",
             "oracle/group.js","oracle/combined.py","oracle/check.py","jni/check.sh")]
    for item in ("setup.py","replay.lsrk","vectors.txt"):
        paths.append(oracle / item)
    paths.extend(files)
    manifest = group / "join.txt"
    if manifest.exists():
        paths.append(manifest)
        for line in manifest.read_text().splitlines():
            path = (group / line).resolve()
            paths.append(path)
            if path.name.endswith("_api.lsrk"):
                paths.append(path.with_name(path.name.replace("_api","")))
    for path in sorted(set(paths)):
        digest.update(str(path.relative_to(root)).encode() + b"\0")
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def sweep():
    start = inputs()
    with TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        path = Path(tmp)
        for name in ("vendor","oracle","shared","jni"):
            shutil.copytree(root/name,path/name)
        for name in ("types.lsrk","GROUPS.tsv"):
            shutil.copyfile(root/name,path/name)
        cmd = 'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./jni/check.sh mutant'
        for file in files:
            result = oracle / (file.stem + ".tsv")
            status = subprocess.run(["kmutate",str(file.relative_to(root)),"--root",".",
                  "--jobs","2","--max","40","--out",str(result),"--run",cmd],cwd=path)
            if status.returncode not in (0,1):
                status.check_returncode()
    assert start == inputs()
    stamp.write_text(start + "\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["refresh"]:
        sweep()
    elif not stamp.exists() or inputs()!=stamp.read_text().strip():
        sys.exit("JNI sweep inputs changed. Run ./check.sh sweep and review each survivor.")
