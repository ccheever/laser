"""Run affected K replay pages from the copy kmutate supplies."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from graph import graph

def run():
    d=Path(os.environ['S'])
    (d/'vectors.txt').write_bytes(Path('oracle/golden.txt').read_bytes())
    subprocess.run([sys.executable,'oracle/replay.py'],check=True, stdout=subprocess.DEVNULL)
    source=subprocess.check_output([sys.executable,'oracle/base.py'],text=True)
    for f in Path('modules').read_text().split():
        source+=Path(f).read_text()
    source+=''.join(p.read_text() for p in sorted(Path('tests').glob('*.lsrk')))
    source+=(d/'replay.lsrk').read_text()
    blocks,defs,tests=graph(source)
    unit=Path(sys.argv[1])
    target=set(re.findall(r'^(?:pub )?fn (\w+)\(',unit.read_text(),re.M))
    # A single edited function only needs its transitive callers. The
    # unchanged copy exercises the union for the entire module first.
    if os.environ.get('GD_UNITS'):
        original=(Path(os.environ['GD_UNITS'])/unit).read_text()
        if original!=unit.read_text():
            old=graph(original)[1]
            changed={k for k in target if defs[k].strip()!=old[k].strip()}
            if changed and any(changed.intersection(c) for c in tests.values()):
                target=changed
    # Constant and record-only units feed all functions.
    roots={k for k,c in tests.items() if not target or target.intersection(c)}
    assert roots
    needed=set().union(*(tests[k] for k in roots))
    omit={body for name,body in defs.items() if name not in needed}
    path=d/'fault.lsrk'
    path.write_text(''.join(block for block in blocks if block not in omit))
    return subprocess.call([os.environ['LASER'],'test',str(path),'--target=native64'])

with tempfile.TemporaryDirectory() as tmp:
    os.environ['S']=tmp
    sys.exit(run())
