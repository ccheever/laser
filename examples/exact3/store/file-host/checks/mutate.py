"""Sweep only named K sources. Copy the transitive test graph for each."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

import seams
import links

def sweep(file):
    p=Path(file)
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        if p.stem in ('directory','name_journal','name_ops'):
            # These operations are exercised through the real handles ABI.
            sources=[Path('checks/retire.txt'),Path('handles/retire.lsrk'),
                     Path('handles/oracle/imports.txt'),Path('handles/directory.lsrk'),
                     Path('core/made.lsrk'),Path('shared/name_tests.lsrk')]
        else:
            sources=[Path('shared',p.stem+'_tests.lsrk')]
        for test in list(sources):
            if test.suffix=='.lsrk':
                sources.extend(links.graph(test.read_text()).values())
        sources += list(map(Path,['checks/seams.py','checks/refusals.cjs','checks/retire.py','oracle/links.py',
                                   'oracle/replay.py','oracle/portable.cjs']))
        for source in set(sources):
            (root/source).parent.mkdir(parents=True,exist_ok=True)
            (root/source).write_bytes(source.read_bytes())
        assert (root/p).read_bytes()==p.read_bytes()
        out=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_sweeps'
        out.mkdir(exist_ok=True)
        command='python3 -B checks/seams.py sample '+p.stem
        if os.environ.get('LANE_ROOT'):
            command='source "$LANE_ROOT/lane-env.sh" && '+command
        dest=out/(p.stem+'.tsv')
        status=subprocess.run(['kmutate',str(p),'--root','.','--run',command,'--out',dest],cwd=root)
        if not dest.is_file() or status.returncode not in (0,1):
            raise SystemExit('failed to sweep '+file)
        print(dest,flush=True)

if __name__=='__main__':
    for path in sys.argv[1:]:
        sweep(path)
