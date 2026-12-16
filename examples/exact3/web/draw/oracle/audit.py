from pathlib import Path as P
import os,subprocess,csv

groups={'selection':'diff','wasm':'module','module':'module','assets':'emit,runtime',
        'carrier':'emit,assets','projection':'children,request','effects':'children,request,path','bytes':'turn',
        'turn':'turn','form':'layout','layout':'layout','writers':'pack',
        'signature':'diff','difference':'diff','manifest':'manifest','publish':'input,assets'}

def limit(f):
    return 4 if f in ('signature','effects') else 3

def audit(work,f):
    path=work/(f+'.tsv')
    cmd=['kmutate',f+'.lsrk','--root','.','--run','./check.sh replay','--max',str(limit(f)),'--out',str(path)]
    print(' '.join(cmd),flush=True)
    env=dict(os.environ,DRAW_BASE=str(P('../../base/snapshot').resolve()),DRAW_SUBSET=groups[f],DRAW_TYPES=str(P('../types.lsrk').resolve()),DRAW_SHARED=str(P('../shared').resolve()))
    p=subprocess.run(cmd,env=env)
    if not path.exists(): raise RuntimeError(f+' audit failed')
    if p.returncode and 'SURVIVED' not in path.read_text(): raise RuntimeError(f+' audit failed')

def report(work):
    results=[]
    for f in groups:
        lines=(work/(f+'.tsv')).read_text().splitlines()
        assert len(lines)==1+limit(f), f
        results+=lines[int(bool(results)):]
    dst=P('mutation-results.tsv')
    dst.write_text('\n'.join(results)+'\n')
    with dst.open() as stream:
        stats=[row['result'] for row in csv.DictReader(stream,delimiter='\t')]
    return dict(command="DRAW_BASE=../../base/snapshot DRAW_SUBSET=$group DRAW_TYPES=../types.lsrk kmutate $file.lsrk --root . --run './check.sh replay' --max $limit --out $TMPDIR/$file.tsv",
                groups=groups,limits={f:limit(f) for f in groups},seeded=len(stats),refused=stats.count('refused'),output=str(dst))

def sweep(work):
    for f in groups: audit(work,f)
    info=report(work)
    if info['refused']!=info['seeded']: raise RuntimeError(str(info))
    return info

if __name__=='__main__':
    sweep(P(os.environ['TMPDIR']))
