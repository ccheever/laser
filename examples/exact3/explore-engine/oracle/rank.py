"""Confirm the one potentially nonterminating sampled change by value."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import join
import mutate
import sample

# With lo <= hi and a nonempty first key the lower-bound search can
# stall at lo == hi. Give it a spare empty row and an equal empty key
# instead. Even the mutant terminates, returning position 2 instead of 1.
EMPTY = '''
pub fn test_ee_rank_empty() -> bool:
	var rows: FixedArray[EeEffect, 2]=fixed_new()
	return ee_rank(edit rows: rows.as_mut_slice(), data: b"", key: b"")==1
'''

def confirm(work):
    source=mutate.select(join.source(),EMPTY,['rank_empty'])
    needle='while lo<hi:'
    assert source.count(needle)==1
    key=hashlib.sha256(json.dumps([sample.common(),sample.digest(['oracle/rank.py']),source],
                                  sort_keys=True).encode()).hexdigest()
    prev=json.loads(Path('evidence.json').read_text())['rung2'].get('rank_control',{})
    if prev.get('signature')==key and prev.get('failures')==[0,1]:
        return prev
    path=work/'rank.lsrk'
    failures=[]
    for n,program in enumerate([source,source.replace(needle,'while lo<=hi:')]):
        path.write_text(program)
        p=subprocess.run([os.environ['LASER'],'test',path,'--json'],capture_output=True,text=True)
        report=json.loads(p.stdout)
        assert bool(p.returncode)==bool(n) and report['failed']==n and report['passed']==1-n,report
        assert not report['fuel_exhausted'] and [e['status'] for e in report['entries']]==['complete']
        failures.append(report['failed'])
    return dict(signature=key,command='$LASER test $CARGO_TARGET_DIR/ee_sessions/rank.lsrk --json',
                file='check.lsrk',edit=['while lo<hi:', 'while lo<=hi:'],failures=failures)
