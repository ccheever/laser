from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess

s = Path(os.environ["TMPDIR"])
source, *vectors = (s / "vectors.lsrk").read_text().split("pub fn test_fs_vector_")


def mutation(row):
    name, case, old, new = row.split("\t")
    path = s / f"mutant_{name.replace('-', '_')}.lsrk"
    old, new = (v.replace("\\n", "\n").replace("\\t", "\t") for v in (old, new))
    assert old in source, name
    body = source.replace(old, new, 1)
    if case.isdigit():
        body += "pub fn test_fs_vector_" + vectors[int(case)]
        case = "vector_" + case
    path.write_text(body)
    run = subprocess.run([os.environ["LASER"], "test", path, "--native-timeout-ms", "3600000"], stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT, text=True)
    (s / f"{name}.mutation.log").write_text(run.stdout)
    if run.returncode == 1 and "invalidated" not in run.stdout and f"FAIL test_fs_{case}:" in run.stdout and "3-arm parity" in run.stdout:
        print("rejected", name, flush=True)
        return None
    print("unconfirmed", name, run.stdout[-500:], flush=True)
    return name


cases = Path("oracle/mutations.tsv").read_text().splitlines()
with ThreadPoolExecutor(max_workers=2) as pool:
    failed = [case for case in pool.map(mutation, cases) if case is not None]
print(len(cases)-len(failed), "mutations rejected")
assert not failed, failed
