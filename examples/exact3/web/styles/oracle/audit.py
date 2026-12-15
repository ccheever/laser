from pathlib import Path as P
import os,shutil,csv,subprocess,shlex
from collections import Counter

def audit(stage,work,sources):
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    for name in sources:
        shutil.copyfile(name,folder/name)
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$STYLE_MUTATE"'
    for name in sources:
        out=work/(name+'.tsv')
        os.environ['STYLE_EDIT']=name
        cmd=['kmutate',name,'--root','.', '--max','40','--seed','1055','--out',out.name,'--run',command]
        stage['commands'].append(shlex.join(cmd))
        proc=subprocess.run(cmd,cwd=folder,env=dict(os.environ,STYLE_MUTATE=str(P('oracle/mutate.py').resolve())),
                            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(proc.stdout[-1200:],flush=True)
        assert proc.returncode in (0,1)
        with (folder/out.name).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        counts=Counter(r['result'] for r in rows)
        stage[name]=dict(counts)
        with P("mutation-survivors.tsv").open() as f:
            allowed=list(csv.DictReader(f,delimiter="\t"))
        key=lambda r: tuple(r[k] for k in ("file","line","class","was","became"))
        assert rows and set(counts)<={"refused","SURVIVED"}
        assert all(r["reason"] for r in allowed)
        assert {key(r) for r in rows if r["result"]=="SURVIVED"} <= {key(r) for r in allowed},counts
