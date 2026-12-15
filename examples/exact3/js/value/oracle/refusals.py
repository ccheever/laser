"""Compare public panic payloads and error ordering on the original and adapter."""
from pathlib import Path
import os
import subprocess

d = Path(os.environ['JV_OUT'])
panic = 'edit source source_name mode path name enum range'.split()
early = 'syntax_before_mode graphql_before_path match_before_name match_before_enum'.split()
for case in panic + early:
    pair = []
    for executable in ('run_harvest','run_adapter'):
        r = subprocess.run([d/executable, 'probe', case], capture_output=True)
        if case in panic:
            prefix = b'cannot set a member' if case=='edit' else (b'index out of bounds' if case in ('source','range') else b'string id')
            assert r.returncode != 0 and r.stderr.startswith(b'payload '+prefix), (case, r)
        else:
            assert r.returncode == 0 and r.stdout, (case, r)
        pair.append((r.stdout,r.stderr))
    assert pair[0] == pair[1], (case,pair)
    print(case, *pair[0])
