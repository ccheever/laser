"""Reproduce the independent audit's surviving edits on isolated copies."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

# Match the failing operation as well as the exit status. A failed build
# or a failure on a different operation is not evidence for the finding.
faults = {
    'M0': ('arms', 'id:d[2]-1-i', 'id:d[2]-1-i', ''),
    'M4': ('arms', 'id:d[2]-1-i', 'id:i', ' 8 0 arg=0: expected [2, 0, 1, 0]'),
    'M7': ('inspect', 'event==18 or event==19', 'event==18', ' 9 0 arg=0: expected [1, 24, 0, 0] got 1 [0,'),
    'M11': ('cells', 'order+%n', 'n', 'arg=2: expected '),
    'M6': ('cells', 'order+%n', 'order+n', 'test_cp_lists_rule_wrap'),
}


def check(name):
    stem, old, new, witness = faults[name]
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
        root = Path(work) / 'lists'
        shutil.copytree(Path.cwd(), root)
        src = root / (stem + '.lsrk')
        text = src.read_text()
        assert text.count(old) == 1
        src.write_text(text.replace(old, new))
        env = dict(os.environ, FAULT=stem, CP_SCHEMA=str(Path('../types.lsrk').resolve()))
        result = subprocess.run([sys.executable, '-B', 'oracle/mutant.py'], cwd=root,
                                env=env, capture_output=True, text=True)
        print(name, result.returncode, result.stdout.strip(), flush=True)
        if bool(result.returncode) != bool(witness) or witness not in result.stderr:
            raise RuntimeError((name, result.stderr[-2048:]))
        return dict(command='python3 -B oracle/audit_faults.py ' + name,
                    exit=result.returncode, expected_failure=bool(witness),
                    replay=result.stdout.strip(), witness=witness.strip())


if __name__ == '__main__':
    check(sys.argv[1])
