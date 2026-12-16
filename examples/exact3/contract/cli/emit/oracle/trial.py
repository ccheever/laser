"""Run from the isolated copy supplied by kmutate, stopping at the first mismatch."""
import os, subprocess, sys
from pathlib import Path

def run(folder, stage):
    parts = ['header', *Path(folder/'order').read_text().split(), stage]
    source = ''.join((folder/name).read_text()+'\n' for name in parts)
    (folder/'trial.lsrk').write_text(source)
    p = subprocess.run([os.environ['LASER'], 'run', 'trial.lsrk', '--entry', 'audit_main'],
                       cwd=folder, stdout=subprocess.PIPE, text=True)
    if p.returncode:
        raise SystemExit(p.returncode)
    return int(p.stdout.strip())

if __name__ == '__main__':
    raise SystemExit(int(run(Path.cwd(), sys.argv[1]) != 0))
