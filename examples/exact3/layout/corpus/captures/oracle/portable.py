"""Additional production build with the complete corpus source list."""
import csv
import hashlib
import json
import os
from pathlib import Path
from aggregate import candidates
from check import COMMANDS, OUT, SOURCES, join, layout, native, run, wasm


def joined():
    groups=csv.DictReader(Path('GROUPS.tsv').read_text().splitlines(),delimiter='\t')
    paths=list(map(Path,SOURCES))
    for group in groups:
        if group['group']!='frames':
            paths.extend(candidates(Path(group['group'])))
    paths.extend(sorted(Path('shared').glob('*.lsrk')))
    unique={}
    for path in paths:
        unique.setdefault(hashlib.sha256(path.read_bytes()).digest(),path)
    source=OUT/'joined.lsrk'
    source.write_text(layout()+join(unique.values()))
    report=dict(sources=len(unique),sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],
                native=native(source),wasm=wasm(source))
    report.update(exercise(source))
    report['commands']=COMMANDS
    print(report)
    Path('captures/oracle/portable.json').write_text(json.dumps(report,indent=2)+'\n')


def exercise(source):
    log=run('node','captures/oracle/store-wasm.cjs',source.with_suffix('.wasm'))
    issued,rows=map(int,log.split()[-2:])
    assert issued==14 and rows==19000
    return dict(rows=rows,issued=issued)
