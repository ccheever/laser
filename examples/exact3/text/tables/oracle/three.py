"""Keep each compiler invocation within the lane's heavy-process budget."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess

scratch = Path(os.environ["TMPDIR"])


def run(pair):
    name, count = pair
    command = [os.environ["LASER"], "test", name + ".lsrk", "--target=native64", "--json"]
    result = subprocess.run(command, cwd=scratch, check=True, stdout=subprocess.PIPE, text=True)
    summary = json.loads(result.stdout)
    assert summary["ok"] and summary["passed"] == count and not summary["failed"]
    assert set(summary["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    print(name, result.stdout.strip(), flush=True)
    return name, summary["passed"]


parts = [(f"full{i}", 34) for i in range(4)] + [("random", 79), ("fixtures", 11)]
with ThreadPoolExecutor(max_workers=2) as workers:
    counts = dict(workers.map(run, parts))
(scratch / "arms.json").write_text(json.dumps(counts))
