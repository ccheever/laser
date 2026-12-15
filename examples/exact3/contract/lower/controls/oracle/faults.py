"""Preserve per-file sweep results only while their K, tests and vectors match."""
from check import *
from mutate import families
from harvest import packets
import csv

def fingerprint(key):
    ops=set(families[key])
    chosen='\n'.join(line for line in (here/'vectors.tsv').read_text().splitlines() if int(line.split('\t',1)[0]) in ops)
    tests=replay((here/'picker.tsv').read_text())+packets(chosen,256)+((here/'limits.lsrk').read_text() if len(ops)==38 or key=='fields' else '')
    return dict(module=sha((src/(key+'.lsrk')).read_bytes()),tests=sha(tests.encode()))

def read_rows(path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
    return rows

def mutations(selected):
    env['CONTROLS_ROOT']=str(root)
    counts={}
    survived=[]
    history=json.loads((here/'mutations.json').read_text())
    for key in selected:
        inputs=fingerprint(key)
        if history.get(key,{}).get('inputs')!=inputs or 'resweep' in sys.argv:
            path=work/(key+'.tsv')
            path.unlink(missing_ok=True)
            cmd='python3 -B oracle/mutate.py '+key
            try:
                run('faults_'+key,'kmutate',key+'.lsrk','--root','.','--run',cmd,'--max','3','--jobs','1','--seed','41','--out',path,cwd=src)
            except SystemExit:
                if not path.exists() or 'SURVIVED' not in path.read_text(): raise
            history[key]=dict(inputs=inputs,compiler=subprocess.check_output([laser,'--version'],text=True).strip(),rows=read_rows(path))
        rows=history[key]['rows']
        counts[key]=[len(rows),sum(r['result']=='refused' for r in rows)]
        for row in rows:
            if row['result']=='SURVIVED':
                print(row,flush=True)
                survived.append(tuple(row[k] for k in ('file','line','was','became')))
    (work/'mutations.json').write_text(json.dumps(history,indent=2)+'\n')
    return counts,survived
if __name__=='__main__':print(mutations(sys.argv[1:] or list(families)))
