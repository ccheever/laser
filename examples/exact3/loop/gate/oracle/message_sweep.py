"""Isolate the message vectors from the table and command sweeps."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import ledger_replay
import message

result=Path('oracle/message-result.txt')
files=['command.lsrk','policy.lsrk','pending.lsrk','diagnostic.lsrk','message.lsrk']
inputs=files+['../types.lsrk','../shared/process_output.lsrk','vendor/base/text.lsrk',
              'oracle/message-vectors.txt','oracle/message-guards.lsrk','oracle/message.py',
              'oracle/ledger_replay.py','oracle/message_sweep.py']


def hashes():
    return {p:hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in inputs}


def replay(mode):
    cases=list(message.tests())
    if mode=='fast':
        cases.pop()
    program=ledger_replay.join(files)+'\n'.join(cases)
    Path('probe.lsrk').write_text(program)
    proc=subprocess.run([os.environ['LASER'],'test','probe.lsrk','--json'],text=True,stdout=subprocess.PIPE)
    if proc.returncode:
        print(proc.stdout[:1200])
        sys.exit(1)
    r=json.loads(proc.stdout)
    entry,=r['entries']
    assert r['ok'] and r['entry_errors']==0 and r['failed']==0 and len(r['arms'])==3
    assert entry['status']=='complete' and len(entry['tests'])==r['passed']==program.count('pub fn test_')
    print(r['passed'])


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
            dest=root/(Path(name).name if name.endswith('.lsrk') and name not in files and not name.startswith('oracle/') else name)
            dest.parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(name,dest)
        stage='python3 -B oracle/message_sweep.py '
        for mode in ('fast','guards'):
            subprocess.run((stage+mode).split(),cwd=root,check=True)
        out=Path(d)/'results.tsv'
        subprocess.run(['kmutate','message.lsrk','--root',str(root),'--fast',stage+'fast',
                        '--run',stage+'guards','--jobs','2','--max','40','--timeout','35',
                        '--out',str(out)],cwd=root)
        rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert before==hashes() and len(rows)==40
    result.write_text(json.dumps(dict(pin=os.environ['K_PIN'],inputs=before,rows=rows),indent=2)+'\n')


if __name__=='__main__':
    if len(sys.argv)>1:
        replay(sys.argv[1])
    else:
        sweep()
