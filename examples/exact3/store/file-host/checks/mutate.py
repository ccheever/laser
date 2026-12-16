"""Sweep only named K sources. Copy the transitive test graph for each."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

import seams
import links

def consumer_files(consumer):
    # Providers without a standalone fixture use their callers' Rust
    # answers. Copy only the K graph and the fixed-vector replay code.
    root=Path(consumer)
    join=root/'join.txt'
    files=[join,root/'oracle/vectors.txt',Path('checks/sample.py'),Path('oracle/clang')]
    files.extend(Path('oracle').glob('*.py'))
    files.extend(Path(name) if name.startswith('vendor/') else root/name
                 for name in join.read_text().splitlines())
    if consumer=='store':
        files.extend([Path('vendor/api/store.lsrk'),root/'oracle/ledger.py',
                      root/'oracle/ledger.txt',root/'oracle/ledger.lsrk'])
    imports=root/'oracle/imports.txt'
    if imports.is_file():
        files.append(imports)
        files.extend(Path(row.split()[0]) for row in imports.read_text().splitlines())
    return files


def sweep(file):
    p=Path(file)
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        consumer={'sw_length':'volume','wh_rate':'store'}.get(p.stem)
        if consumer:
            sources=consumer_files(consumer)
        elif p.stem in ('directory','name_journal','name_ops'):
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
            shutil.copy(source,root/source)
        assert (root/p).read_bytes()==p.read_bytes()
        out=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_sweeps'
        out.mkdir(exist_ok=True)
        command='python3 -B checks/seams.py sample '+p.stem
        prefix='source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
        fast=[]
        if consumer:
            fast=['--fast',prefix+'python3 -B checks/sample.py '+consumer]
            command='python3 -B oracle/group.py '+consumer+' mutant'
        dest=out/(p.stem+'.tsv')
        status=subprocess.run(['kmutate',str(p),'--root','.','--max','40','--jobs','2',*fast,'--run',prefix+command,'--out',dest],cwd=root)
        if not dest.is_file() or status.returncode not in (0,1):
            raise SystemExit('failed to sweep '+file)
        print(dest,flush=True)

if __name__=='__main__':
    for path in sys.argv[1:]:
        sweep(path)
