"""Require matching K source, pins and all requested executions before reporting."""
import csv, json, os, hashlib
from pathlib import Path

def retry(work,r):
    """Retry a surviving seed against the final corpus. Try all matching positions."""
    import subprocess, sys, tempfile, shutil
    cmd=[sys.executable,'-B',str(Path('oracle/mutant.py').resolve())]
    p=Path(r['file'])
    source=Path('plan')/p if p.name in ('resource.lsrk','stream.lsrk') else p
    lines=source.read_text().splitlines(keepends=True)
    index=int(r['line'])-1
    line=lines[index]
    was=r['was']
    assert was in line
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        for f in Path('order').read_text().split()+['order','oracle/state.lsrk','plan/resource.lsrk','plan/stream.lsrk']:
            shutil.copyfile(f,root/Path(f).name)
        for at in [-1]+[i for i in range(len(line)) if line.startswith(was,i)]:
            if at>=0:
                lines[index]=line[:at]+r['became']+line[at+len(was):]
                (root/p).write_text(''.join(lines))
            result=subprocess.run(cmd,cwd=root,capture_output=True,text=True,env=dict(os.environ,WEB_MUTATION=p.stem))
            if result.returncode!=(0 if at<0 else 41):
                raise RuntimeError(f'{p} line {index+1} col {at} exit {result.returncode}'+result.stderr[-600:])

def audit(work,files):
    def rows(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter='\t'))
    def key(r):
        return tuple(r[x] for x in ('file','line','class','was','became'))
    allowed={key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    summary={}
    for file in files:
        p=Path(file+'.lsrk')
        if file in ('resource','stream'): p=Path('plan')/p
        data=rows(work/(file+'.tsv'))
        text=p.read_text().splitlines()
        assert len(data)==40
        for r in data:
            assert r['file']==p.name and text[int(r['line'])-1].strip().startswith(r['source'].strip()), r
        refused=sum(r['result']=='refused' for r in data)
        equivalent=sum(r['result']=='SURVIVED' and key(r) in allowed for r in data)
        retries=[]
        for r in data:
            if r['result']=='SURVIVED' and key(r) not in allowed:
                retry(work,r)
                retries.append([r['line'],r['was'],r['became']])
        assert refused+equivalent+len(retries)==40 and refused>0
        summary[file]=dict(seeded=len(data),refused=refused+len(retries),equivalent=equivalent,rechecked=retries)
    return summary

def original_tests(work):
    rust=Path(os.environ['RUST_TREE'])
    copy=work/'checkout'
    # Check whole integration trees, both crate test modules and the
    # trailing Rust tests in files whose production bodies were replaced.
    checks={}
    for folder in ('web/tests','session/verify'):
        originals={f.relative_to(rust) for f in (rust/folder).rglob('*.rs')}
        assert originals and originals=={f.relative_to(copy) for f in (copy/folder).rglob('*.rs')}
        for path in originals:
            assert (rust/path).read_bytes()==(copy/path).read_bytes(),path
        checks[folder]=len(originals)
    for name in ('image_hint_tests','img_dims','media','assets'):
        path=Path('web/src',name+'.rs')
        source=(rust/path).read_bytes()
        linked=(copy/path).read_bytes()
        if name=='image_hint_tests':
            assert source==linked
        else:
            start=b'#[test]\nfn conditional_photos' if name=='assets' else b'#[cfg(test)]'
            source=source[source.index(start):]
            assert linked.endswith(source),path
        checks[str(path)]=hashlib.sha256(source).hexdigest()
    path=Path('contract/lower/src/images.rs')
    source=(rust/path).read_bytes()
    tests=source[source.index(b'#[cfg(test)]\npub(crate) mod tests'):]
    assert (copy/path).read_bytes().endswith(tests)
    checks[str(path)]=hashlib.sha256(tests).hexdigest()
    return checks

def check_trace(stage):
    unit,root=stage['unit'],stage['root-assets']
    assert unit['passed']==11 and root['passed']==5
    def entries(suite):
        records=[k.split(chr(9)) for k,v in suite['observed'].items() if v>0]
        return {r[0] for r in records},{r[-1] for r in records}
    names,api=entries(unit)
    required={'collect','dims','inspect','install','media','policy','row','url_for','urls','walk'}
    assert required|{'decode','hint'}<=api and len(names)>=10
    hints=[n for n in names if 'image_hint_tests::' in n]
    assert len(hints)==4
    assert all('cl_images_check_value' in stage['binding_calls'][n] for n in hints)
    stage['hint_cases']=sorted(hints)
    calls,api=entries(root)
    assert required<=api and len(calls)==5
    assert all(root['observed'].get(name+chr(9)+'collect',0)>0 for name in calls)
    stage['traced_unit_cases']=len(names)
    stage['traced_root_cases']=len(calls)

def assemble(work,integrated=True):
    def read(name):return json.loads((work/(name+'.json')).read_text())
    out=read('vectors')
    whole=read('full') if integrated else out
    faults=read('seeds')
    files=Path('order').read_text().split()
    sha=hashlib.sha256('\n'.join(Path(f).read_text() for f in files).encode()).hexdigest()
    for key in ['compiler_pin','rust_pin','host']:
        assert out[key]==whole[key]==faults[key]
    assert out['compiler_pin']==os.environ['K_PIN'] and out['rust_pin']==os.environ['EXACT3_PIN']
    assert sha==out['rung1']['sha256']==whole['rung1']['sha256']==faults['sha256']
    assert 'failure' not in out and 'failure' not in faults
    from seeds import faults as requested
    assert faults['seeds']['refused']==[f[0] for f in requested]
    out['rung2']['commands'].extend(['./check.sh seeds','./check.sh mutations'])
    out['rung2']['refused']=faults['seeds']['refused']
    out['rung2']['kmutate']=dict(seed=41,files=audit(work/'mutations',['resource','stream']+[f[:-5] for f in files if f!='imports.lsrk']))
    assert out['rung1']['plan']==whole['rung1']['plan']
    if not integrated:
        Path('evidence.json').write_text(json.dumps(out,indent=2)+'\n')
        return
    out['rung3']=whole['rung3']
    out['rung3']['original_tests']=original_tests(work)
    from integration import target_counts
    for name in ('exact-session-verify','exact-static-web'):
        if name in out['rung3']:
            raw=(work/(name+'.log')).read_text(errors='replace')
            suite=out['rung3'][name]
            suite.update(target_counts(raw))
            if name in out['rung3']['failed_suites']:
                suite['output']='oracle/failures/'+name+'.txt'
            elif name=='exact-static-web':
                assert suite['summaries']==len(out['rung3']['targets'])+2
    if not {'unit','root-assets'}.intersection(out['rung3'].get('failed_suites',[])):
        check_trace(out['rung3'])
    if (work/'doc-retry.json').exists():
        out['rung3']['doc_retry']=read('doc-retry')
    if (work/'storage-retry.json').exists():
        out['rung3']['storage_retry']=read('storage-retry')
    if 'failure' in whole: out['failure']=whole['failure']
    Path('evidence.json').write_text(json.dumps(out,indent=2)+'\n')
    if 'failure' in out: raise RuntimeError(out['failure'])
    assert not out['rung3']['failed_suites']

if __name__=='__main__':
    import sys
    print(audit(Path(os.environ['TMPDIR'])/'mutations',sys.argv[1:]))
