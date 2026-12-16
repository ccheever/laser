"""Evidence boundaries shared between clean checks and local incremental runs."""
import csv, hashlib, json, os, re, subprocess
from pathlib import Path

def sources(tree):
    snapshot=Path('vendor/base/SNAPSHOT').read_text().strip()
    for f in Path('vendor/base').glob('*.lsrk'):
        assert (Path('../../base/snapshot')/snapshot/f.name).read_bytes()==f.read_bytes(),f
    print('base snapshot',snapshot,flush=True)
    for f in Path('vendor/process').glob('*.lsrk'):
        assert (Path('../process')/f.name).read_bytes()==f.read_bytes(),f
    with open('coverage.csv') as stream:
        rows=list(csv.DictReader(stream))
    assert len(rows)==8
    assert all(len((tree/r['rust_path']).read_bytes().splitlines())==int(r['rust_lines']) for r in rows)
    return snapshot

def dependent_count(tree,run):
    args=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    packages=json.loads(next(s for s in run(args,tree).splitlines() if s.startswith('{')))['packages']
    return [p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])]

def protocol(work,module,run,laser,lit):
    cases=Path('oracle/protocol.lsrk').read_text()
    for i,(file,kind,debug) in enumerate([('wrapper',1,'false'),('wrapper-debug',1,'true'),('private',0,'false'),('simulator',2,'false')]):
        expected=Path('oracle',file+'.txt').read_text()
        actual="/a path:/other's bin" if kind==2 else '/actual/cargo'
        cases+=f"""
fn test_lo_artifacts_script_{i}() -> bool:
	var dst: FixedArray[u8,{len(expected)}]=fixed_new()
	let n=lo_artifacts_script(mode: {kind},root: b"/root's checkout",dir: b"/cache/child's guard",real: {lit(actual)},declared: {debug},debug: {debug},edit dst: dst.as_mut_slice())
	return n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
"""
    (work/'protocol.lsrk').write_text(module.read_text()+'\n'+cases)
    report=json.loads(run([laser,'test','protocol.lsrk','--json']))
    assert report['ok'] and report['passed']==cases.count('fn test_lo_artifacts_')
    assert report['entry_errors']==0 and [e['status'] for e in report['entries']]==['complete']
    assert len(report['arms'])==3
    return [t['name'] for t in report['entries'][0]['tests']]

def summary(log):
    content=log.read_text()
    rows=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',content,re.M))
    assert len(rows)==51 and 'test result:' in content,content[-1200:]
    return dict(passed=list(rows.values()).count('ok'),failed=[k for k,v in rows.items() if v=='FAILED'])

def keep_failure(path,name):
    text=path.read_text()
    if 'failures:\n' in text:
        failure=text[text.index('failures:\n'):]
        for key in ['CARGO_TARGET_DIR','LANE_ROOT','RUST_TREE']:
            if os.environ.get(key):
                failure=failure.replace(os.environ[key],'$'+key)
        Path('oracle',name+'-failures.log').write_text(failure)
