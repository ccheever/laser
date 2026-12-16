"""Positive replay of the actual sibling imports and a focused mutation pass."""
from pathlib import Path
import csv, hashlib, json, os, re, shlex, shutil, subprocess, sys
here=Path(__file__).resolve().parent
root=here.parent
sys.path.insert(0,str(root.parent/'oracle'))
from focus import focus, decl
from test_report import complete

def program():
    source=(root/'published.lsrk').read_text()
    imports,tests=(here/'live.lsrk').read_text().split('\n',1)
    return imports+'\n'+source+tests

def mutation(fast):
    work=Path(os.environ['KMUTATE_ROOT'])
    api=Path(os.environ['SVG_API'])
    source=(root/'published.lsrk').read_text()
    strip=lambda s:re.sub(r'(?m)^from .* import .*$','',s)
    body=api.read_text()+'\n'+strip(source)
    tests=strip((here/'live.lsrk').read_text())
    # Select only the tests that reach the changed function. The whole
    # positive replay remains the control on an unchanged copy.
    if fast:
        original=(api.parent/'published.lsrk').read_text()
        if original!=source:
            line=next(i for i,(l,r) in enumerate(zip(original.splitlines(),source.splitlines())) if l!=r)
            target=list(decl.finditer('\n'.join(source.splitlines()[:line+1])))[-1][1]
            batches=tests.split('@export_abi\n')[1:]
            tests=''.join('@export_abi\n'+b for b in batches if target in focus(body+'\n// probe\n','\n// probe\n',b))
            assert tests,target
    path=work/'svg_shared.lsrk'
    path.write_text(focus(body+tests,tests,''))
    cmd=[os.environ['LASER'],'test',path,'--json']
    result=subprocess.run(cmd,capture_output=True,text=True)
    parsed=json.loads(result.stdout)
    complete(parsed,[path],bool(result.returncode))
    print(result.stdout)
    sys.exit(result.returncode)

def digest(api):
    h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    paths=[root/'published.lsrk',here/'live.lsrk',here/'published.py',here/'join.py',root.parent/'oracle/focus.py',root.parent/'oracle/test_report.py',here/'published.txt']
    inputs={str(p.relative_to(root.parent)):h(p) for p in paths}
    vendors=root.parent/'vendor'
    inputs['vendor']=hashlib.sha256(json.dumps({str(p.relative_to(vendors)):h(p) for p in sorted(vendors.rglob('*')) if p.is_file()},sort_keys=True).encode()).hexdigest()
    return dict(inputs,api=h(api),pin=os.environ['K_PIN'],binary=h(Path(shutil.which(os.environ['LASER']))))

def sweep():
    import join
    sys.argv=[sys.argv[0]]
    import check
    work=check.target/'svg-published'
    work.mkdir(parents=True,exist_ok=True)
    join.prepare(work,check)
    api=work/'api.lsrk'
    env=dict(os.environ,SVG_API=str(api))
    key=digest(api)
    cmd=['kmutate','svg/published.lsrk','--root','.','--max','40','--jobs','2',
         '--fast','python3 -B svg/oracle/published.py fast','--run','python3 -B svg/oracle/published.py whole']
    output=work/'sweep.tsv'
    output.unlink(missing_ok=True)
    (work/'invalid').unlink(missing_ok=True)
    result=subprocess.run([*cmd,'--out',output],env=env)
    assert not (work/'invalid').exists(), 'invalid or incomplete mutation replay'
    with output.open() as stream: rows=list(csv.DictReader(stream,delimiter='\t'))
    assert len(rows)==40 and key==digest(api)
    assert all(r['result'] in ('refused','SURVIVED') for r in rows)
    left=[r for r in rows if r['result']=='SURVIVED']
    assert result.returncode==int(bool(left))
    result=dict(inputs=key,command=shlex.join(cmd),results=rows)
    (here/'published.json').write_text(json.dumps(result,indent=2)+'\n')
    print(left)

def check_imports(c,work):
    path=work/'client.lsrk'
    path.write_text(program())
    report=json.loads(c.run(c.laser,'test',path,'--json'))
    assert report['ok'] and report['arms']==c.arms and report['passed']>0
    wasm=work/'client.wasm'
    proof=json.loads(c.run(c.laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
    tests=json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert proof['ok'] and len(tests)==report['passed']
    c.stage['published_imports']=dict(passed=report['passed'],arms=c.arms,wasm=tests)

if __name__=='__main__':
    if len(sys.argv)>1:
        try:
            mutation(sys.argv[1]=='fast')
        except Exception:
            (Path(os.environ['SVG_API']).parent/'invalid').touch()
            raise
    else: sweep()
