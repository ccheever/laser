"""Run kmutate against focused portions of the same differential suite."""
import hashlib,csv,os,re,shutil,subprocess,sys
from pathlib import Path
from collections import OrderedDict

def focused(source,needle):
    # Retain original declaration order and the exact transitive callees.
    heads=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:const|fn|record|sum) (\w+)',source,re.M))
    items=OrderedDict((h[1],source[h.start():heads[i+1].start() if i+1<len(heads) else None]) for i,h in enumerate(heads))
    todo=[k for k in items if re.match('test_cl_graphics_('+needle+')_',k)]
    assert todo,needle
    seen=set()
    while todo:
        k=todo.pop()
        if k in seen:continue
        seen.add(k)
        text=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',items[k])
        todo.extend(set(re.findall(r'\b\w+',text)).intersection(items)-seen)
    return '\n'.join(items[k] for k in items if k in seen)

GROUPS={'tags':'tags|svg','hoist':'tree','ink':'ink|tint','tint':'tint','symbols':'symbols','advice':'symbols',
        'coerce':'svg','placement':'svg','length':'svg','motion':'motion','frames':'frames','choices':'choices','compose':'compose'}

def identity(source,group,before):
    # A recorded sweep holds while everything it ran is unchanged: the
    # compiler, this script, the file, and the focused program that the
    # sweep runs. That program holds every reachable shared and vendored
    # definition, this group's tests and the vectors they embed.
    h=hashlib.sha256()
    for part in (os.environ['K_PIN'],Path(__file__).read_text(),before,focused(source,group)):
        h.update(hashlib.sha256(part.encode()).digest())
    return h.hexdigest()

def exercise(root,work,parts):
    os.environ['TMPDIR']=str(work)
    source=(work/'test.lsrk').read_text()
    results=[]
    for part in parts:
        stem=Path(part).stem
        group=GROUPS[stem]
        before=(root/part).read_text()
        key=identity(source,group,before)
        with (root/'oracle/trials.tsv').open() as f:
            rows=[r for r in csv.DictReader(f,delimiter='\t') if r['file']==part and r['sha256']==key]
        if rows and 'resweep' not in sys.argv:
            print(part,'retained',len(rows),rows[0]['compiler'][:12],key[:12],flush=True)
            results.extend(rows)
            continue
        staging=work/('mutate_'+stem)
        if staging.exists(): shutil.rmtree(staging)
        staging.mkdir()
        shutil.copyfile(root/part,staging/part)
        # Recompute reachability after substituting the mutated implementation.
        assert source.count(before)==1,part
        (staging/'input').write_text(source.replace(before,'@@MUTANT@@'))
        shutil.copyfile(root/'oracle/mutate.py',staging/'trial.py')
        # The cheapest stage that can refuse: this file's group of replayed
        # Rust vectors and K tests, on native, sanitizer and Pilot. No Rust
        # build and no other group's tests. A survivor here needs a vector,
        # a test or a recorded equivalence. This stage is the cheapest that
        # refuses, so it is both the fast command and the whole command;
        # kmutate repeats it only on the faults it accepts.
        cmd='python3 -B trial.py '+part+' "'+group+'" trial.lsrk && "$LASER" test trial.lsrk --pilot-fuel 200000000'
        tsv=work/(stem+'.tsv')
        tsv.unlink(missing_ok=True)
        p=subprocess.run(['kmutate',part,'--root','.','--fast',cmd,'--run',cmd,'--max','40','--jobs','2','--seed','1254','--out',str(tsv)],
                         cwd=staging,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(stem+'.mutations')).write_text(p.stdout)
        print(part,p.returncode,p.stdout[-600:],flush=True)
        assert tsv.exists() and p.returncode in [0,1],p.stdout[-2000:]
        with tsv.open() as file: rows=list(csv.DictReader(file,delimiter='\t'))
        assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows),[r['result'] for r in rows]
        for r in rows: r.update(compiler=os.environ['K_PIN'],sha256=key)
        results.extend(rows)
    return results

if __name__=='__main__':
    if Path('input').is_file():
        source=Path('input').read_text().replace('@@MUTANT@@',Path(sys.argv[1]).read_text())
        Path(sys.argv[3]).write_text(focused(source,sys.argv[2]))
    else:
        exercise(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'graphics',sys.argv[1:])
