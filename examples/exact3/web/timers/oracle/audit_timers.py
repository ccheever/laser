from pathlib import Path
import hashlib,json,os,subprocess,shlex,csv,shutil
from collections import Counter

def audit(work,stage,parts,reuse=False):
    folder=work/'audit'
    folder.mkdir(exist_ok=True)
    for src in Path('.').glob('*.lsrk'):
        shutil.copyfile(src,folder/src.name)
    for name in parts:
        if reuse and name=='turn_work':
            prior=json.loads(Path('oracle/turn-sweep.json').read_text())
            vectors=b''.join(line for line in Path('oracle/vectors.tsv').read_bytes().splitlines(True) if line.startswith(b'turn\t'))
            if (prior['source']==hashlib.sha256(Path('turn_work.lsrk').read_bytes()).hexdigest()
                and prior['vectors']==hashlib.sha256(vectors).hexdigest()):
                stage[name]=prior['results']
                stage['retained_turn_sweep']=prior
                print('Retained turn_work sweep',prior,flush=True)
                continue
        command='if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; python3 -B "$TIMER_MUTATE"'
        cmd=['kmutate',name+'.lsrk','--root','.','--run',command,'--seed','1172','--max','40','--jobs',os.environ.get('TIMER_JOBS','2'),'--timeout','600','--out','../'+name+'.tsv']
        stage['commands'].append('TIMER_PART='+name+' TIMER_MUTATE=$GROUP/oracle/mutate.py '+shlex.join(cmd))
        print(stage['commands'][-1],flush=True)
        p=subprocess.run(cmd,cwd=folder,env=dict(os.environ,TIMER_PART=name,TIMER_MUTATE=str(Path('oracle/mutate.py').resolve())),capture_output=True,text=True)
        log=p.stdout+p.stderr
        (work/(name+'.log')).write_text(log)
        print(log[-1100:],flush=True)
        assert p.returncode in (0,1) and 'unchanged copy passed' in log
        rows=list(csv.DictReader((work/(name+'.tsv')).open(),delimiter='\t'))
        counts=Counter(r['result'] for r in rows)
        assert rows and set(counts)<={'SURVIVED','refused'}
        stage[name]=dict(counts)
        with Path("mutation-survivors.tsv").open() as notes:
            reviewed=list(csv.DictReader(notes,delimiter='\t'))
        assert all(r['reason'].strip() for r in reviewed)
        def key(r):
            return tuple(r[f] for f in ('file','line','class','was','became'))
        actual=Counter(key(r) for r in rows if r['result']=='SURVIVED')
        expected=Counter(key(r) for r in reviewed if r['file']==name+'.lsrk')
        if actual!=expected:
            raise RuntimeError(f'Unexplained mutations {actual-expected} or stale reviews {expected-actual}')
