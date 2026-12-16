"""Exhaustive mutation sweep of one fault class over K files.

./check.sh sweep [CLASS] [FILE...] seeds every fault kmutate generates
for CLASS (1 conditions, 2 arithmetic, 3 constants; default 1) with
kmutate's own fault generator and runner, tests each on the wasm arm
(every host can run it) and records the result in sweep-CLASS.tsv.
A survivor needs a vector, or a line in mutation-survivors.tsv giving
the reason the changed program is the same program."""
import os, shutil, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from importlib.machinery import SourceFileLoader
from pathlib import Path
from audit import groups, equivalent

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
    jobs=int(os.environ.get('SWEEP_JOBS','3'))
    table=Path(f'sweep-{cls}.tsv')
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
            command='python3 -B "$HISTORY_GROUP/oracle/faults.py" --reach '+rel
            base=tmp/'base'
            shutil.copytree(root,base,ignore=skip)
            code,secs=km.run(command,str(base),600)
            shutil.rmtree(base)
            assert code==0,(name,'unchanged copy fails')
            def one(item):
                i,(c,s,e,rep)=item
                old=previous.get(site((c,s,e,rep)),set())
                if recheck and len(old)==1 and 'SURVIVED' not in old:
                    ln,was,became=site((c,s,e,rep))
                    text=src[src.rfind('\n',0,s)+1:src.find('\n',s)].strip()
                    return (s,'\t'.join([rel,ln,was,became,next(iter(old)),text]))
                d=tmp/f'{name}-{i}'
                shutil.copytree(root,d,ignore=skip)
                (d/rel).write_text(src[:s]+rep+src[e:])
                code,secs=km.run(command,str(d),600)
                shutil.rmtree(d,ignore_errors=True)
                ln=src.count('\n',0,s)+1
                text=src[src.rfind('\n',0,s)+1:src.find('\n',s)].strip()
                was,became=src[s:e].strip(),rep.strip() or '(removed)'
                result='SURVIVED' if code==0 else 'timeout' if code=='timeout' else 'refused'
                if result=='SURVIVED' and equivalent([rel,str(ln),was,became]): result='equivalent'
                return (s,'\t'.join([rel,str(ln),was,became,result,text]))
            with ThreadPoolExecutor(jobs) as ex: rows=sorted(ex.map(one,enumerate(faults)))
            kept[rel]=[r for _,r in rows]
            counts={k:sum(1 for _,r in rows if r.split('\t')[4]==k) for k in ('refused','equivalent','SURVIVED','timeout')}
            print(name,len(rows),counts,flush=True)
            table.write_text('file\tline\twas\tbecame\tresult\tsource\n'+''.join(l+'\n' for n in sorted(kept) for l in kept[n]))
    finally:
        shutil.rmtree(tmp,ignore_errors=True)

if __name__=='__main__':
    main(sys.argv[1:])
