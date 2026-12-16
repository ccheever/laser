"""Replay a mutant against the Rust vectors for the edited K module."""
from pathlib import Path
import csv, os, re, subprocess, sys
src=Path(__file__).resolve().parent.parent

def names(text):
    return re.findall(r'^(?:pub )?(?:fn|record|const|sum) (\w+)',text,re.M)

def program(deps,body,tests,part,fast):
    decl={}
    for block in re.split(r'\n(?=[^ \t\n])',deps+'\n'+body+'\n'+tests):
        ns=names(block)
        if ns: decl[ns[0]]=block
    refs={k:set(re.findall(r'\b\w+\b',v)).intersection(decl) for k,v in decl.items()}
    active=set(names(part))
    while True:
        extra={name for name,uses in refs.items() if active&uses}-active
        if not extra: break
        active.update(extra)
    selected=sorted(k for k in active if k.startswith('test_cl_attributes_'))
    if fast:
        focused=[k for k in selected if k.startswith(tuple('test_cl_attributes_'+g for g in fast))]
        if focused: selected=focused
    assert selected
    live=set(selected)
    todo=selected.copy()
    while todo:
        extra=refs[todo.pop()]-live
        todo.extend(extra)
        live.update(extra)
    text='\n'.join(v for k,v in decl.items() if k in live)
    text+='\npub fn main() -> u32:\n  facets fuel\n'
    return text+''.join(f'  if not {t}(): return {i}\n' for i,t in enumerate(selected,1))+'  return 0\n',selected

def run_program(directory,source):
    (directory/'mutant.lsrk').write_text(source)
    return subprocess.run([os.environ['LASER'],'run','mutant.lsrk','--entry','main'],
        cwd=directory,capture_output=True,text=True)

def replay():
    root=Path.cwd()
    work=Path(os.environ['CL_ATTR_WORK'])
    part=sys.argv[2]
    body='\n'.join((root/p).read_text() for p in (root/'sources.txt').read_text().splitlines() if not p.startswith('vendor/'))
    focus={'tables.lsrk':['body_','content_','div_','tag_','parent_'],
           'scroll_bounds.lsrk':['scroll_'], 'shared.lsrk':['scroll_','content_','shared_']}
    fast=focus.get(part) if sys.argv[1]=='fast' else None
    source,_=program((work/'prefix.lsrk').read_text(),body,(work/'tests.lsrk').read_text(),
                     (root/part).read_text(),fast)
    p=run_program(root,source)
    if p.returncode: print(p.stderr[-500:])
    sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)

def regressions(work,run,deps,body,tests):
    # Independent edits, including both ways of losing even negations.
    edits=[
        ('M6','tables.lsrk','first==CL_NONE or group!=list','first==CL_NONE','body_'),
        ('M10','scroll_bounds.lsrk','if top and (','if top or (','scroll_'),
        ('M12','shared.lsrk','if a[p]==5: return -n','if a[p]>=5: return -n','scroll_'),
        ('M13','shared.lsrk','k>=4 and k<=6','k>=4 and k<=5','scroll_')]
    controls=set()
    failures={}
    for name,file,old,new,group in edits:
        assert body.count(old)==1,old
        for change in (False,True):
            if not change and group in controls: continue
            text=body.replace(old,new) if change else body
            source,selected=program(deps,text,tests,(src/file).read_text(),[group])
            assert all(t.startswith('test_cl_attributes_'+group) for t in selected)
            (work/'mutant.lsrk').write_text(source)
            key=name if change else group+'control'
            result=int(run(key,os.environ['LASER'],'run','mutant.lsrk','--entry','main').strip())
            if change:
                assert 1<=result<=len(selected),name
                failures[name]=selected[result-1]
            else:
                assert result==0
                controls.add(group)
    print('refused audit edits',failures,flush=True)
    return failures

def sweep(work,deps,tests,parts):
    os.environ['CL_ATTR_WORK']=str(work)
    (work/'prefix.lsrk').write_text(deps)
    (work/'tests.lsrk').write_text(tests)
    audit=[]
    for part in parts:
        command='python3 -B oracle/mutate.py '
        out=work/(part+'.tsv')
        out.unlink(missing_ok=True)
        args=['kmutate',part,'--root','.','--fast',command+'fast '+part,'--run',command+'replay '+part,
              '--max','40','--jobs','2','--seed','1153','--out',str(out)]
        p=subprocess.run(args,cwd=src,capture_output=True,text=True)
        print(part,p.stdout[-1500:],p.stderr[-500:],flush=True)
        if not out.exists(): sys.exit(p.stderr+p.stdout)
        with out.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        possible=int(re.search(r'(\d+) possible faults',p.stdout)[1])
        assert len(rows)==min(40,possible),part
        assert rows and p.returncode==int(any(r['result']=='SURVIVED' for r in rows))
        audit.extend(rows)
    return audit

if __name__=='__main__': replay()
