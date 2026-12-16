"""Keep this optional extension's trials separate from the core and Apple ledgers."""
import csv,json,os,subprocess
from pathlib import Path
from cli_cases import order
from sweep import hashes,matches

def trials(scratch):
    key='shared/local_release.lsrk'
    scripts=['cli_cases.py','cli_fault.py','cli_trials.py','cli_edges.lsrk',
             'order','cli-order','cli-fixtures.jsonl','vectors.jsonl','replay.py','selection.py']
    inputs=dict(compiler_pin=os.environ['K_PIN'],sources=hashes(order),
                harness=hashes(['oracle/'+f for f in scripts]))
    saved=Path('oracle/cli-trials.json')
    trial=json.loads(saved.read_text()) if saved.exists() else {}
    reuse=trial.get('inputs')==inputs
    out=scratch/'cli-samples'
    if not reuse:
        out.mkdir(exist_ok=True)
        (out/'witnesses').write_text('')
        cmd=['kmutate',key,'--root','.','--seed','1','--jobs','2','--max','8','--timeout','3600',
             '--out',str(out/'results.tsv'),'--fast','exec python3 -B oracle/cli_fault.py quick',
             '--run','exec python3 -B oracle/cli_fault.py']
        env=dict(os.environ,SCHEMA_CACHE=str(out),SCHEMA_ORIGINAL=str(Path.cwd()))
        subprocess.run(cmd,env=env,check=True)
        witnesses=[line.split() for line in (out/'witnesses').read_text().splitlines()]
        with (out/'results.tsv').open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        results=[]
        for row in rows:
            assert row['file']==key and row['result']=='refused'
            i=next(i for i,w in enumerate(witnesses) if w[0]==row['line'] and matches(row,bytes.fromhex(w[3]).decode()))
            _,test,arm,_=witnesses.pop(i)
            results.append(dict(line=int(row['line']),old=row['was'],new=row['became'],test=test,arm=arm))
        assert not witnesses
        trial=dict(inputs=inputs,command=['$SCRATCH/results.tsv' if a==str(out/'results.tsv') else a for a in cmd],refused=results)
    assert len(trial['refused'])==8 and all(x['test'].startswith('test_cli_') for x in trial['refused'])
    (scratch/'cli-trials.json').write_text(json.dumps(trial,indent=2)+'\n')
    return reuse,trial

if __name__=='__main__':
    print('Reused',trials(Path(os.environ['SCHEMA_SCRATCH']))[0])
