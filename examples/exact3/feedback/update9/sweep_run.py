"""usage: sweep_run.py CRATE OUTDIR N   (cwd = examples/exact3; sweep_stage.py already wrote OUTDIR; TR names the compiler)
Runs every mutant twice with the trial compiler: all three arms, then --arm native-o3."""
import sys,os,json,time,signal,subprocess as sp,random,re
from importlib.machinery import SourceFileLoader
from pathlib import Path as P
crate,out,N=sys.argv[1],P(sys.argv[2]).resolve(),int(sys.argv[3])
TR=os.environ['TR']
import shutil
km=SourceFileLoader('km',os.environ.get('KMUTATE') or shutil.which('kmutate')).load_module()
E=P.cwd()
base=(out/'base.txt').read_text(); unit=(out/'unit.txt').read_text()
sys.argv=[sys.argv[0],crate,str(out)]
# rebuild make() exactly as stage.py does
if crate=='color':
    os.chdir(E/'color'); sys.path.insert(0,'oracle'); import guards
    inputs=['oracle/probe.lsrk','oracle/primaries.lsrk','oracle/replay.lsrk','tests.lsrk','oracle/cases_x86_64.lsrk']
    tail=''.join(P(p).read_text() for p in inputs); make=lambda l:l+guards.predicates(l)+tail
elif crate=='regions':
    os.chdir(E/'engine/core-regions'); sys.path.insert(0,'oracle'); tail=P('oracle/private.lsrk').read_text()+'\n'+P('oracle/vectors.lsrk').read_text(); make=lambda r:r+tail
else:
    os.chdir(E/'web/output'); sys.path.insert(0,'oracle'); from replay import tests
    suite='\n'.join(tests({})); make=lambda s:s+'\n'+suite
os.chdir(out)
fs=km.faults(unit); rng=random.Random(1); picked=[]
for c in (1,2,3):
    g=[f for f in fs if f[0]==c]; rng.shuffle(g); picked+=g
# spread over classes: take round-robin so a short sweep still covers arithmetic and constants
by={c:[f for f in picked if f[0]==c] for c in (1,2,3)}; sel=[]
while len(sel)<N and any(by.values()):
    for c in (1,2,3):
        if by[c] and len(sel)<N: sel.append(by[c].pop(0))
def run(args,timeout):
    t=time.monotonic()
    p=sp.Popen([TR,*args],stdout=sp.PIPE,stderr=sp.STDOUT,start_new_session=True,
               env=dict(os.environ,LASER_CACHE_DIR=str(out/('cache-'+('o3' if '--arm' in args else 'all')))))
    timer=[None]
    import threading
    def kill():
        try: os.killpg(p.pid,9)
        except ProcessLookupError: pass
    th=threading.Timer(timeout,kill); th.start()
    data=p.stdout.read(); _,st,ru=os.wait4(p.pid,0); th.cancel()
    rc=os.waitstatus_to_exitcode(st)
    return dict(rc=rc,wall=time.monotonic()-t,cpu=ru.ru_utime+ru.ru_stime,out=data.decode(errors='replace'))
def summarize(r):
    try: j=json.loads(r['out'][r['out'].index('{'):])
    except Exception: return dict(rc=r['rc'],wall=r['wall'],cpu=r['cpu'],json=None,head=r['out'][:300])
    arms={}
    for f in j.get('failures',[]):
        for a in ('pilot','native-o3','native-asan-ubsan'):
            if a in f: arms.setdefault(a,[]).append(f['test'])
    ent=j['entries'][0] if j.get('entries') else {}
    return dict(rc=r['rc'],wall=r['wall'],cpu=r['cpu'],ok=j.get('ok'),passed=j.get('passed'),failed=j.get('failed'),
                status=ent.get('status'),error=ent.get('error'),fuel=j.get('fuel_exhausted'),
                failing_arms={a:len(v) for a,v in arms.items()},failures=j.get('failures',[])[:6],
                completed=ent.get('completed_arms'))
res=out/'results.jsonl'
done={json.loads(l)['id'] for l in open(res)} if res.exists() else set()
if 'base' not in done:
    a=summarize(run(['test','test.lsrk','--json'],3600)); o=summarize(run(['test','test.lsrk','--arm','native-o3','--json'],3600))
    open(res,'a').write(json.dumps(dict(id='base',all=a,o3=o))+'\n')
    assert a['ok'] and o['ok'],(a,o)
basewall=max(json.loads(open(res).readline())['all']['wall'],60)
for i,(c,s,e,rep) in enumerate(sel):
    mid=f'm{i}'
    if mid in done: continue
    mutated=unit[:s]+rep+unit[e:]
    (out/f'{mid}.lsrk').write_text(make(base.replace(unit,mutated,1)))
    ln=unit.count('\n',0,s)+1
    a=summarize(run(['test',f'{mid}.lsrk','--json'],basewall*4+120))
    o=summarize(run(['test',f'{mid}.lsrk','--arm','native-o3','--json'],basewall*4+120))
    row=dict(id=mid,line=ln,cls=c,was=unit[s:e].strip(),became=rep.strip() or '(removed)',all=a,o3=o)
    open(res,'a').write(json.dumps(row)+'\n'); os.remove(out/f'{mid}.lsrk')
    print(mid,ln,a['rc'],o['rc'],round(a['cpu'],1),round(o['cpu'],1),a.get('failing_arms'),flush=True)
