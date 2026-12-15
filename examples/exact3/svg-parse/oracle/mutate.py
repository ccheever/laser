"""Check isolated edits. A compile error never kills a mutant."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os
import subprocess

d = Path(os.environ["D"])
lines = Path("oracle/mutations.txt").read_text().splitlines()


def run(seed):
    i, line = seed
    label, before, after = line.split("|")
    stem = "schema_test" if label == "schema" else "replay"
    source = (d / (stem + ".lsrk")).read_text()
    assert before in source and before != after
    f = d / f"mutant_{i}.lsrk"
    f.write_text(source.replace(before, after, 1))
    result = subprocess.run(
        [os.environ["LASER"], "test", str(f), "--target=native64"],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    (d / f"mutation-{i}.log").write_text(result.stdout)
    refused = [x for x in result.stdout.splitlines() if "FAIL test_svg_" in x]
    if result.returncode == 0 or not refused:
        return label, f"{i} {label} {result.stdout[:500]}"
    return None, f"{i} {label} {len(refused)} {refused[0][:95]}"


failures = []
with ThreadPoolExecutor(max_workers=2) as workers:
    for failure, message in workers.map(run, enumerate(lines, 1)):
        print(message, flush=True)
        if failure:
            failures.append(failure)
if failures:
    raise SystemExit(f"unconfirmed mutations {failures}")
print("all mutations rejected")
