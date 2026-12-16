"""Small three-arm builds for one kmutate fault at a time.

The probe replays every committed vector group whose test reaches a
declaration of the named K file, plus the private K tests.
"""
import re, subprocess, os, sys
from pathlib import Path

# check.py reads its work directory from TMPDIR; the probe writes only here.
os.environ.setdefault('TMPDIR', str(Path.cwd()))
from mutations import declarations, reachable
from check import library, replay, laser
from source import module

def closure(defs, text):
    todo=[text]
    used=set()
    while todo:
        for name in set(re.findall(r'\b\w+\b',todo.pop())) & defs.keys() - used:
            used.add(name)
            todo.append(defs[name])
    return used

def program(target, machine=None):
    """The probe for one K file, or for every group with target 'all',
    joined for the host or for the named machine."""
    src=library(machine)+"\n"+Path("oracle/frame_check.lsrk").read_text()
    defs=declarations(src)
    rows=[s.split('\t') for f in sorted(Path('oracle').rglob('vectors.tsv')) for s in f.read_text().splitlines()]
    groups={}
    for row in rows:
        groups.setdefault(row[0],[]).append(row)
    chosen=[]
    if target=='all':
        chosen=rows
    else:
        own=set(declarations(module(target)).keys())
        assert own, target
        for tag,xs in groups.items():
            if closure(defs,replay(xs[:1])) & own:
                chosen.extend(xs)
    private='\n'.join(Path(p).read_text() for p in ['oracle/private.lsrk','oracle/audit/private.lsrk',*sorted(map(str,Path('repro').glob('*.lsrk')))])
    assert chosen, target
    return chosen,reachable(src,replay(chosen)+'\n'+private)

if __name__=='__main__':
    target=Path(sys.argv[1]).stem
    chosen,text=program(target)
    Path('probe.lsrk').write_text(text)
    print(f'probe {target}: {len(chosen)} vectors from {sorted({r[0] for r in chosen})}',file=sys.stderr)
    sys.exit(subprocess.run([laser,'test','probe.lsrk','--native-timeout-ms','3600000']).returncode)
