"""One private working copy per mutation. Keep the parent join outside that copy."""
from check import *
from mutate import families
import csv
def mutations(selected):
    env['CONTROLS_ROOT']=str(root)
    counts={}
    survived=[]
    for key in selected:
        path=work/(key+'.tsv')
        path.unlink(missing_ok=True)
        cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '+key
        try: result=run('faults_'+key,'kmutate',key+'.lsrk','--root','.','--run',cmd,'--max','3','--jobs','1','--seed','41','--out',path,cwd=src)
        except SystemExit as exc:
            if not path.exists() or 'SURVIVED' not in path.read_text(): raise
            result=str(exc)
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows),result
        counts[key]=[len(rows),sum(r['result']=='refused' for r in rows)]
        for row in rows:
            if row['result']=='SURVIVED':
                print(row,flush=True)
                survived.append(tuple(row[k] for k in ('file','line','was','became')))
    return counts,survived
if __name__=='__main__':print(mutations(sys.argv[1:] or list(families)))
