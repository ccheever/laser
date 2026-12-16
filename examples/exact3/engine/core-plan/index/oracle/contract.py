"""Check the one weakened requires against an invalid base in isolation."""
import json
from pathlib import Path

from check import evidence
from sources import body, inline
from sweep import replay
from targeted import targeted

ZERO_BASE = """
pub fn test_cp_zero_base() -> bool:
	facets no_gc
	return cp_work_replacement(current: 0, reads: 0, central: 0, n: 0, base: 0, exhausted: true)==CP_UNUSED
"""


def work_faults():
    try:
        targeted('work')
        return
    except AssertionError as error:
        # A passing K suite can't call an entry with a false requires.
        # Only replay this particular failure of the positive sweep.
        report = json.loads(Path('index/oracle/work_faults.json').read_text())
        rows = report['rows']
        if error.args != (rows,) or not rows:
            raise
        survivors = [r for r in rows if r['result']!='refused']
        if len(survivors)!=1:
            raise
        row = survivors[0]
        if (row['result'],row['source'],row['was'],row['became']) != (
                'SURVIVED','requires base>0','>','>='):
            raise
    lines = inline('index/host/work.lsrk').splitlines(keepends=True)
    i = int(row['line'])-1
    assert lines[i].strip()==row['source']
    prefix = body(True)
    def probe(base):
        return replay(prefix+''.join(lines)+ZERO_BASE.replace('base: 0', 'base: '+str(base)))

    # Generation exhaustion skips tree arithmetic. A zero base must
    # still fail at the precondition, even on this early return.
    assert probe(1)=='accepted' and probe(0)=='refused'
    lines[i] = lines[i].replace(row['was'],row['became'])
    assert probe(1)=='accepted' and probe(0)=='accepted'
    evidence['rungs']['2'].append(dict(
        command='kmutate --fast --max 4 --jobs 2 index/host/work.lsrk + Wasm zero-base contract',
        mutation='host work', tried=len(rows), refused=len(rows), sha256=report['sha256'],
        contract_retests=[row['line']]))
