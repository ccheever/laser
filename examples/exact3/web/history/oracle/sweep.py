"""Exhaustive mutation sweep of one fault class over K files.

./check.sh sweep [CLASS] [FILE...] seeds every fault kmutate generates
for CLASS (1 conditions, 2 arithmetic, 3 constants; default 1) with
kmutate's own fault generator and runner, tests each on the wasm arm
(every host can run it) and records the result in sweep-CLASS.tsv.
A survivor needs a vector, or a line in mutation-survivors.tsv giving
the reason the changed program is the same program.

A pass runs at most SWEEP_MAX (40) new faults of a file on at most two
jobs. sweep-CLASS.json records, per file, the compiler pin and the hash of
every input the command reads (audit.fingerprint); rows recorded under
another hash are dropped, except under SWEEP_RECHECK=1, which retests only
survivors and keeps refused rows. That is sound only when vectors and tests
were appended since, never changed or removed."""
import json, os, shutil, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from importlib.machinery import SourceFileLoader
from pathlib import Path
from audit import groups, equivalent, fingerprint

def kmutate():
    for d in os.environ['PATH'].split(os.pathsep):
        p=Path(d)/'kmutate'
        if p.exists(): return SourceFileLoader('kmutate',str(p)).load_module()
    raise SystemExit('kmutate is not on PATH')

def main(args):
    cls=int(args[0]) if args and args[0].isdigit() else 1
    names=[a for a in args if not a.isdigit()] or list(groups)
    km=kmutate()
    os.environ.update(HISTORY_GROUP=str(Path.cwd()),HISTORY_TEST_WASM='1')
    jobs=min(2,int(os.environ.get('SWEEP_JOBS','2')))
    limit=int(os.environ.get('SWEEP_MAX','40'))
    table=Path(f'sweep-{cls}.tsv')
    manifest=Path(f'sweep-{cls}.json')
    hashes=json.loads(manifest.read_text()) if manifest.exists() else {}
    kept={}
    if table.exists():
        for line in table.read_text().splitlines()[1:]:
            kept.setdefault(line.split('\t')[0],[]).append(line)
    root=Path.cwd()
    skip=shutil.ignore_patterns('target','.git','laser-cache','node_modules')
    tmp=Path(tempfile.mkdtemp(prefix='sweep-',dir=os.environ['TMPDIR']))
    try:
        for name in names:
            rel=name+'.lsrk'
            src=(root/rel).read_text()
            faults=[f for f in km.faults(src) if f[0]==cls]
            # SWEEP_RECHECK=1 retests only the faults whose site survived
            # last time and keeps every other recorded result.
            previous={}
            for row in kept.get(rel,[]):
                f=row.split('\t')
                previous.setdefault((f[1],f[2],f[3]),set()).add(f[4])
            def site(f):
                c,s,e,rep=f
                return (str(src.count('\n',0,s)+1),src[s:e].strip(),rep.strip() or '(removed)')
            recheck=os.environ.get('SWEEP_RECHECK')=='1' and previous
            inputs=fingerprint(name)
            if not recheck and hashes.get(name,{}).get('inputs')!=inputs: previous={}
            command='python3 -B "$HISTORY_GROUP/oracle/faults.py" --reach '+rel
            # Keep a single recorded result (under RECHECK, any but a
            # survivor), run up to the budget in fault order, leave the
            # rest pending for the next pass.
            order=[]
            budget=limit
            for i,f in enumerate(faults):
                old=previous.get(site(f),set())
                if len(old)==1 and 'pending' not in old and not (recheck and 'SURVIVED' in old): order.append((i,f,next(iter(old))))
                elif budget>0:
                    budget-=1
                    order.append((i,f,None))
                else: order.append((i,f,'pending'))
            if any(r is None for _,_,r in order):
                base=tmp/'base'
                shutil.copytree(root,base,ignore=skip)
                code,secs=km.run(command,str(base),600)
                shutil.rmtree(base)
                assert code==0,(name,'unchanged copy fails')
            def one(item):
                i,(c,s,e,rep),result=item
                ln=src.count('\n',0,s)+1
                text=src[src.rfind('\n',0,s)+1:src.find('\n',s)].strip()
                was,became=src[s:e].strip(),rep.strip() or '(removed)'
                if result is None:
                    d=tmp/f'{name}-{i}'
                    shutil.copytree(root,d,ignore=skip)
                    (d/rel).write_text(src[:s]+rep+src[e:])
                    code,secs=km.run(command,str(d),600)
                    shutil.rmtree(d,ignore_errors=True)
                    result='SURVIVED' if code==0 else 'timeout' if code=='timeout' else 'refused'
                if result=='SURVIVED' and equivalent([rel,str(ln),was,became]): result='equivalent'
                return (s,'\t'.join([rel,str(ln),was,became,result,text]))
            with ThreadPoolExecutor(jobs) as ex: rows=sorted(ex.map(one,order))
            kept[rel]=[r for _,r in rows]
            counts={k:sum(1 for _,r in rows if r.split('\t')[4]==k) for k in ('refused','equivalent','SURVIVED','timeout','pending')}
            print(name,len(rows),counts,flush=True)
            hashes[name]=dict(pin=os.environ['K_PIN'],inputs=inputs,complete=counts['pending']==0)
            manifest.write_text(json.dumps(hashes,indent=2,sort_keys=True)+'\n')
            table.write_text('file\tline\twas\tbecame\tresult\tsource\n'+''.join(l+'\n' for n in sorted(kept) for l in kept[n]))
    finally:
        shutil.rmtree(tmp,ignore_errors=True)

if __name__=='__main__':
    main(sys.argv[1:])
