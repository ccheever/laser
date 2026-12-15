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

def exercise(root,work,parts):
    os.environ['TMPDIR']=str(work)
    source=(work/'test.lsrk').read_text()
    groups={'tags':'tags|svg','hoist':'tree','ink':'ink|tint','tint':'tint','symbols':'symbols','advice':'symbols',
            'coerce':'svg','placement':'svg','length':'svg','motion':'motion','frames':'frames','choices':'choices','compose':'compose'}
    results=[]
    for part in parts:
        stem=Path(part).stem
        staging=work/('mutate_'+stem)
        staging.mkdir(exist_ok=True)
        shutil.copyfile(root/part,staging/part)
        # Recompute reachability after substituting the mutated implementation.
        before=(root/part).read_text()
        assert source.count(before)==1,part
        (staging/'input').write_text(source.replace(before,'@@MUTANT@@'))
        shutil.copyfile(root/'oracle/mutate.py',staging/'trial.py')
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B trial.py '+part+' "'+groups[stem]+'" && "$LASER" test trial.lsrk --pilot-fuel 200000000'
        tsv=work/(stem+'.tsv')
        cache=work/(stem+'.key')
        key=hashlib.sha256((focused(source,groups[stem])+before+os.environ['K_PIN']+Path(__file__).read_text()).encode()).hexdigest()
        if tsv.exists() and cache.exists() and cache.read_text()==key:
            with tsv.open() as file: rows=list(csv.DictReader(file,delimiter='\t'))
            if len(rows)==3:
                results.extend(rows)
                print(part,'verified cached trial',key[:12],flush=True)
                continue
        tsv.unlink(missing_ok=True)
        p=subprocess.run(['kmutate',part,'--root','.', '--run',cmd,'--max','3','--seed','1254','--out',str(tsv)],cwd=staging,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(stem+'.mutations')).write_text(p.stdout)
        print(part,p.returncode,p.stdout[-600:],flush=True)
        assert tsv.exists() and p.returncode in [0,1]
        with tsv.open() as file: rows=list(csv.DictReader(file,delimiter='\t'))
        assert len(rows)==3 and all(r['result'] in ['refused','SURVIVED'] for r in rows)
        cache.write_text(key)
        results.extend(rows)
    return results

if __name__=='__main__':
    if Path('input').is_file():
        source=Path('input').read_text().replace('@@MUTANT@@',Path(sys.argv[1]).read_text())
        Path('trial.lsrk').write_text(focused(source,sys.argv[2]))
    else:
        exercise(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'graphics',sys.argv[1:])
