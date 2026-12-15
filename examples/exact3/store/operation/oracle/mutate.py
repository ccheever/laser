"""Replay immutable Rust answers against one source edit per run."""
import json
import os
import subprocess
import sys
sys.dont_write_bytecode = True
from native import replay
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

s = Path(os.environ['S'])
base = (s/'all.lsrk').read_text()


def reject(row):
    name, before, after = row.split('\t')
    before, after = [v.replace(r'\n', '\n').replace(r'\t','\t') for v in (before, after)]
    assert before in base, name
    path = s / f'mutant_{name}.lsrk'
    path.write_text(base.replace(before, after, 1))
    result = subprocess.run([os.environ['LASER'], 'test', str(path), '--json'],
                            text=True, capture_output=True)
    (s / f'mutant_{name}.log').write_text(result.stdout + result.stderr)
    path.unlink()
    try:
        failed = json.loads(result.stdout)['failed']
    except (ValueError, KeyError):
        failed = 0
    if failed:
        assert result.returncode != 0
    else:
        # A compiler failure cannot earn a rejection.
        result.check_returncode()
        assert json.loads(result.stdout)['ok']
    full = []
    if not failed or name in ('a09_group', 'a11_text'):
        full = replay(name, base.replace(before, after, 1))
        assert full, f"{name} survived full native replay"
    print(name, failed, *full, flush=True)
    return failed > 0 or bool(full)


assert not replay('original', base), "unmodified native stream failed"
with ThreadPoolExecutor(max_workers=int(os.environ.get("OP_JOBS", "2"))) as pool:
    results = list(pool.map(reject, Path("oracle/mutations.tsv").read_text().splitlines()))
assert all(results), "a mutant survived or did not reach assertions"
