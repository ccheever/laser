"""Exercise the ordinary proof cache separately from block admission."""
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import shlex
import subprocess as sp
import sys
import tempfile
import time

from edits import prepare
from variants import HERE, LASER, ROOT

DRIVER = """
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import laser
if sys.argv[2] != '-':
    laser.CBMC = Path(sys.argv[2])
sys.argv = sys.argv[3:]
sys.exit(laser.main())
"""


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identify():
    sys.path.insert(0, str(LASER.parent))
    import laser
    import judge

    def read(*args):
        return sp.check_output(args, cwd=ROOT, text=True).strip().splitlines()[0]

    return laser.CBMC, dict(revision=read('git', 'rev-parse', 'HEAD'), python=platform.python_version(),
        platform=platform.platform(), clang=read('clang', '--version'), cbmc=read(laser.CBMC, '--version'),
        cbmc_sha256=digest(laser.CBMC), block_checker_sha256=digest(judge.TOOL),
        sources={f: digest(HERE / f) for f in ('edits.py', 'changes.json', 'variants.py', 'scanner.lsr', 'prover.py')})


def compare(root):
    cbmc, tools = identify()
    src, primed, fresh = [root / s for s in ('reader', 'primed', 'fresh')]
    prepare(src, 'initial', False)
    tool, log = root / 'alternate', root / 'calls'
    tool.write_text('#!/bin/sh\necho call >> "$RUNS"\nexec ' + shlex.quote(str(cbmc)) + ' "$@"\n')
    tool.chmod(0o700)
    names = ['scanner.find', 'plain_end', 'segment', 'copy_segment', 'string', 'probe']
    records = []
    for name, cache, alt, reused in [
        ('original', primed, False, 0), ('original-repeat', primed, False, 6),
        ('changed', primed, True, 0), ('changed-repeat', primed, True, 6),
        ('changed-empty', fresh, True, 0),
    ]:
        log.write_bytes(b'')
        env = dict(os.environ, LASER_CACHE=str(cache), RUNS=str(log))
        cmd = [sys.executable, '-B', '-c', DRIVER, LASER.parent, tool if alt else '-',
               LASER, 'stops', src / 'json.lsr', *names, '--seconds', '12', '--jobs', '1']
        start = time.monotonic()
        run = sp.run(cmd, env=env, capture_output=True, text=True, timeout=120)
        elapsed = time.monotonic() - start
        text = (run.stdout + run.stderr).replace(str(root), 'TRIAL').strip()
        assert run.returncode == 0 and '6 of 6 functions fail no check' in text, text
        count = re.search(r'(\d+) known from before', text)
        assert (int(count[1]) if count else 0) == reused, text
        calls = len(log.read_text().splitlines())
        assert bool(calls) == (alt and not reused), (name, calls)
        verdict = re.sub(r' \([\d.]+ s(?:, \d+ known from before)?\)', '', text)
        if records and records[0]['verdict'] != verdict:
            raise ValueError('verdict changed after changing prover identity')
        records.append(dict(case=name, seconds=round(elapsed, 3), known=reused,
                            delegated_calls=calls if alt else None, verdict=verdict))
    return dict(tools=tools, selection=names, runs=records)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        print(json.dumps(compare(Path(tmp)), indent=2))
