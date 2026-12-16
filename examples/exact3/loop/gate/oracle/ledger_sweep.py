"""Only the new table, outcome and debit operations need fresh faults."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

result=Path('oracle/ledger-result.txt')
inputs=['ledger.lsrk','command.lsrk','policy.lsrk','diagnostic.lsrk','pending.lsrk','vendor/base/text.lsrk',
        '../types.lsrk','oracle/ledger-vectors.txt','oracle/ledger-guards.lsrk',
        'oracle/ledger_replay.py','oracle/ledger_sweep.py']


def hashes():
    return {p:hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in inputs}


def verify():
    report=json.loads(result.read_text())
    assert report['pin']==os.environ['K_PIN'] and report['inputs']==hashes()
    rows=report['rows']
    assert len(rows)==40
    known={(r['file'],r['line'],r['was'],r['became']) for r in
           csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t') if r['reason']}
    for r in rows:
        assert r['result'].upper()=='REFUSED' or (r['result']=='SURVIVED' and
               (r['file'],r['line'],r['was'],r['became']) in known), r
    return dict(pin=report['pin'],seeded=len(rows),refused=sum(r['result']!='SURVIVED' for r in rows))


def sweep():
    before=hashes()
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        root=Path(d)/'gate'
        for name in inputs:
            dest=root/('types.lsrk' if name=='../types.lsrk' else name)
            dest.parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(name,dest)
        stage='python3 -B oracle/ledger_replay.py '
        for mode in ('fast','guards'):
            subprocess.run((stage+mode).split(),cwd=root,check=True)
        out=Path(d)/'results.tsv'
        subprocess.run(['kmutate','ledger.lsrk','--root',str(root),'--fast',stage+'fast',
                        '--run',stage+'guards','--jobs','2','--max','40','--timeout','35',
                        '--out',str(out)],cwd=root)
        rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert before==hashes() and len(rows)==40
    result.write_text(json.dumps(dict(pin=os.environ['K_PIN'],inputs=before,rows=rows),indent=2)+'\n')


if __name__=='__main__':
    sweep()
