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
        rows=list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))
    stats=[row['result'] for row in rows]
    # A fault the check accepts must be recorded in mutation-survivors.tsv
    # (same file, line, original and mutation) with its reason.
    with open('mutation-survivors.tsv') as stream:
        known={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE)}
    accepted=[r for r in rows if r['result']!='refused']
    recorded=[r for r in accepted if (r['file'],r['line'],r['was'],r['became']) in known]
    return dict(command="DRAW_BASE=../../base/snapshot DRAW_SUBSET=$group DRAW_TYPES=../types.lsrk kmutate $file.lsrk --root . --run './check.sh replay' --max $limit --out $TMPDIR/$file.tsv",
                groups=groups,limits={f:limit(f) for f in groups},seeded=len(stats),refused=stats.count('refused'),
                recorded_survivors=[f"{r['file']}:{r['line']} {r['was']} -> {r['became']}" for r in recorded],
                unrecorded=[f"{r['file']}:{r['line']} {r['was']} -> {r['became']} ({r['result']})" for r in accepted if r not in recorded],
                output=str(dst))

def sweep(work):
    for f in groups: audit(work,f)
    info=report(work)
    if info['unrecorded']: raise RuntimeError(str(info))
    return info

if __name__=='__main__':
    sweep(P(os.environ['TMPDIR']))
