"""Test non-equivalent ledger survivors individually after their first sweep."""
from pathlib import Path
import hashlib
import json
import shutil
import tempfile

import check
import ledger_replay
import ledger_sweep

extra=Path('oracle/ledger-extra.lsrk')
record=Path('oracle/ledger-extra.txt')


def digest():
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in [Path(__file__),extra,ledger_sweep.result]}


def edits():
    for r in json.loads(ledger_sweep.result.read_text())['rows']:
        if r['result']=='SURVIVED' and r['line']!='17':
            yield [r['line'],r['was'],r['became']]


def verify():
    result=json.loads(record.read_text())
    assert result['digest']==digest()
    assert [row[:3] for row in result['faults'] if row[3]>0]==list(edits())
    return result


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=check.work) as d:
        check.work=Path(d)
        shutil.copy('../types.lsrk',d)
        shutil.copy('vendor/base/text.lsrk',d)
        check.tests=lambda:[extra.read_text()]
        source=ledger_replay.join(['command.lsrk','policy.lsrk','diagnostic.lsrk','pending.lsrk','ledger.lsrk'])
        clean=check.replay(source)
        faults=[]
        for line,old,new in edits():
            before=Path('ledger.lsrk').read_text().splitlines()[int(line)-1]
            assert before.count(old)==1 and source.count(before)==1
            changed=source.replace(before,before.replace(old,new))
            faults.append([line,old,new,check.replay(changed,True)])
        print(clean,faults)
        record.write_text(json.dumps(dict(digest=digest(),original=clean,faults=faults),indent=2)+'\n')
