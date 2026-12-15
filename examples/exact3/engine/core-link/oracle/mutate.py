"""Run seeded faults on copies. Compare only against the frozen Rust answers."""
import csv,os,subprocess,sys
from pathlib import Path

def mutate(root,work,files):
    rows=[]
    for name in files:
        path=work/(name+'.tsv')
        cmd=['kmutate',name,'--root','.','--jobs','1','--seed','1','--max','4',
             '--out',str(path),'--run','./check.sh replay '+name]
        result=subprocess.run(cmd,cwd=root)
        with path.open() as f:
            cases=list(csv.DictReader(f,delimiter='\t'))
            if not cases or (result.returncode and all(c['result']=='refused' for c in cases)):
                raise RuntimeError(name)
            rows.extend(cases)
    with (root/'mutation-results.tsv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print('refused',sum(c['result']=='refused' for c in rows),'of',len(rows))
if __name__=='__main__':
    root=Path.cwd()
    files=sys.argv[1:] or [s for s in Path('join.txt').read_text().splitlines() if '/' not in s]
    mutate(root,Path(os.environ['CARGO_TARGET_DIR']),files)
