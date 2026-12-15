"""Use transitive callers of each edited module for the native sweep."""
from pathlib import Path
import os, re, sys, subprocess, csv
src=Path(__file__).resolve().parent.parent

def names(text):
    return re.findall(r'^(?:pub )?(?:fn|record|const|sum) (\w+)',text,re.M)

def replay():
    root=Path.cwd()
    work=Path(os.environ['CL_ATTR_WORK'])
    part=sys.argv[2]
    all_src=(work/'prefix.lsrk').read_text()+'\n'+'\n'.join((root/p).read_text() for p in (root/'sources.txt').read_text().splitlines() if not p.startswith('vendor/'))+'\n'+(work/'tests.lsrk').read_text()
    decl={}
    for block in re.split(r'\n(?=[^ \t\n])',all_src):
        ns=names(block)
        if ns: decl[ns[0]]=block
    refs={k:set(re.findall(r'\b\w+\b',v)).intersection(decl) for k,v in decl.items()}
    active=set(names((root/part).read_text()))
    while True:
        extra={name for name,uses in refs.items() if active&uses}-active
        if not extra: break
        active.update(extra)
    tests=sorted(k for k in active if k.startswith('test_cl_attributes_'))
    assert tests
    live=set(tests)
    todo=tests.copy()
    while todo:
        extra=refs[todo.pop()]-live
        todo.extend(extra)
        live.update(extra)
    body='\n'.join(v for k,v in decl.items() if k in live)
    body+='\npub fn main() -> u32:\n  facets fuel\n'
    body+=''.join('  if not '+t+'(): return 1\n' for t in tests)+'  return 0\n'
    (root/'mutant.lsrk').write_text(body)
    p=subprocess.run([os.environ['LASER'],'run','mutant.lsrk','--entry','main'],capture_output=True,text=True)
    if p.returncode: print(p.stderr[-500:])
    sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)

def sweep(work,deps,tests,parts):
    os.environ['CL_ATTR_WORK']=str(work)
    (work/'prefix.lsrk').write_text(deps)
    (work/'tests.lsrk').write_text(tests)
    audit=[]
    for part in parts:
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py replay '+part
        out=work/(part+'.tsv')
        out.unlink(missing_ok=True)
        args=['kmutate',part,'--root','.','--run',command,'--max','8','--seed','1153','--out',str(out)]
        p=subprocess.run(args,cwd=src,capture_output=True,text=True)
        print(part,p.stdout[-600:],p.stderr[-300:],flush=True)
        if not out.exists(): sys.exit(p.stderr+p.stdout)
        with out.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and p.returncode==int(any(r['result']=='SURVIVED' for r in rows))
        audit.extend(rows)
    with (work/'audit.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(audit[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(audit)
    return audit

if __name__=='__main__': replay()
