"""Only reuse trials with identical inputs and intact result files."""
import csv, json, os, subprocess
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from audit import executable, hash_file, identity, results
from directed import faults

PINS=Path('mutation-pins.json')
TABLE=Path('mutation-results.tsv')
DIRECTED=Path('directed-results.json')

def outputs():
    return {p.name:hash_file(p) for p in [TABLE,DIRECTED] if p.is_file()}

def mutations(work, env):
    key=identity(work)
    prev=json.loads(PINS.read_text()) if PINS.exists() else {}
    cached=(prev.get('identity')==key and TABLE.is_file() and DIRECTED.is_file()
            and prev.get('outputs')==outputs())
    command='python3 -B oracle/mutations.py'
    if cached:
        print('mutation replay verified',hash_file(PINS),flush=True)
        table=[TABLE]
        path=DIRECTED
    else:
        # One sequential kmutate worker and one sequential directed worker.
        def launch(script):
            subprocess.run(['python3','-Bu','oracle/'+script+'.py'],env=env,check=True)
        with ThreadPoolExecutor(max_workers=2) as pool:
            jobs=[pool.submit(launch,k) for k in ('audit','directed')]
            for job in jobs: job.result()
        table=[work/(f+'.tsv') for f in executable()]
        path=work/'directed.json'
        assert identity(work)==key, 'mutation inputs changed during the run'
    rows,audit=results(table)
    direct=json.loads(path.read_text())
    assert direct['control']>0 and direct['refused']==len(faults)
    assert [(r['file'],r['was'],r['became']) for r in direct['trials']]==[(f+'.lsrk',a,b) for f,a,b in faults]
    assert all(r['first_failure'] for r in direct['trials'])
    if not cached:
        with TABLE.open('w') as out:
            writer=csv.DictWriter(out,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(rows)
        DIRECTED.write_bytes(path.read_bytes())
        if not audit['survivors']:
            PINS.write_text(json.dumps(dict(identity=key,outputs=outputs()),sort_keys=True,indent=2)+'\n')
    audit.update(command=command,cached=cached,pin_sha256=hash_file(PINS) if PINS.exists() else None)
    direct.update(cached=cached)
    return audit,direct

if __name__=='__main__':
    audit,direct=mutations(Path(os.environ['EMIT_WORK']),os.environ.copy())
    print(audit,direct['refused'])
    raise SystemExit(int(bool(audit['survivors'])))
