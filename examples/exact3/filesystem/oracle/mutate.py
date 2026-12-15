import os
from pathlib import Path
import subprocess

s = Path(os.environ["TMPDIR"])
source, *vectors = (s / "vectors.lsrk").read_text().split("pub fn test_fs_vector_")
path = s / f"mutant{os.getpid()}.lsrk"
failed, passed = [], []
for row in Path("oracle/mutations.tsv").read_text().splitlines():
    name, case, old, new = row.split("\t")
    assert old in source, name
    body = source.replace(old, new, 1)
    if case.isdigit():
        body += "pub fn test_fs_vector_" + vectors[int(case)]
        case = "vector_" + case
    path.write_text(body)
    run = subprocess.run([os.environ["LASER"], "test", path], stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT, text=True)
    (s / f"{name}.mutation.log").write_text(run.stdout)
    if run.returncode and f"FAIL test_fs_{case}:" in run.stdout and "3-arm parity" in run.stdout:
        passed.append(name)
        print("rejected", name, flush=True)
    else:
        failed.append(name)
        print("unconfirmed", name, run.stdout[-500:], flush=True)
print(len(passed), "mutations rejected")
assert not failed, failed
