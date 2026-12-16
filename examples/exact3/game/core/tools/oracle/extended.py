"""Pin independent mutation inputs by reachable K declarations per owner."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
import sys
import tempfile
import fixed
from filter import select

home=fixed.home
oracle=fixed.oracle
laser=fixed.laser


base_library=fixed.library

def library():
    sys.path.insert(0,str(fixed.core/'oracle'))
    from shared import internal
    provider=internal(fixed.core/'shared/parsed.lsrk')
    return base_library().replace('// An immutable selection',provider+'\n// An immutable selection',1)


def groups():
    prior=list(json.loads((home/'mutation.json').read_text()))
    names=[Path(n).stem for n in (home/'join').read_text().splitlines()]
    assert len(names)==len(set(names)) and set(names[:len(prior)])==set(prior)
    return names[:len(prior)],names[len(prior):]


def verify_prior():
    # Keep the first ten sweeps on their original exact compilation unit.
    # Rebuild that unit exclusively from the live source and require that
    # every byte still passes the original verifier, including the pin.
    prior,extra=groups()
    with tempfile.TemporaryDirectory(dir=Path.cwd()) as temp:
        t=Path(temp)
        t.joinpath('join').write_text(''.join(n+'.lsrk\n' for n in prior))
        for n in prior:
            for name in (n+'.lsrk','mutation-'+n+'.tsv'):
                shutil.copyfile(home/name,t/name)
        shutil.copyfile(home/'mutation.json',t/'mutation.json')
        shutil.copytree(home/'vendor',t/'vendor')
        shutil.copytree(oracle,t/'oracle')
        sp.run([sys.executable,'-B',t/'oracle/fingerprint.py','verify'],cwd=t,
               env=dict(os.environ,TOOLS_CORE=str(fixed.core)),check=True)
    return json.loads((home/'mutation.json').read_text())


def batch(subject):
    src=library()+'\n'+(oracle/'cases'/f'{subject}.lsrk').read_text()
    if subject=='detail':
        from vectors import raw
        for i,line in enumerate((oracle/'selector.tsv').read_text().splitlines()):
            a,b,tag=line.split('\t')
            src+=f'\npub fn test_gc_tools_diff_more_{i}() -> bool:\n\treturn gc_tools_expect(a: {raw(a)}, b: {raw(b)}, tag: {tag}, status: 0)\n'
        for i,line in enumerate((oracle/'stock.tsv').read_text().splitlines()):
            if not line.startswith('save\t'): continue
            _,a,b,deep,status,tag,path,x,y=line.split('\t')
            if tag not in ('0','1','3','4','5') or status!='0': continue
            cases=f"""
pub fn test_gc_tools_diff_stock_{i}() -> bool:
	var a: FixedArray[u8,128]=fixed_new()
	var b: FixedArray[u8,128]=fixed_new()
	var ids: FixedArray[u64,1]=fixed_new()
	let d=gc_tools_explain_trial(a: {raw(a)}, b: {raw(b)}, deep: {deep}, retained: false, resumed: 0, skip: ids.as_slice().take(0), cap: 256, edit x: a.as_mut_slice(), edit y: b.as_mut_slice())
	return d.status==0 and d.section=={tag} and d.x=={len(x)} and d.y=={len(y)} and a.as_slice().eq_at(0,{fixed.lit(x)}) and b.as_slice().eq_at(0,{fixed.lit(y)})
"""
            src+=cases
    return select(src,'diff')


def fast(subject):
    s=batch(subject)
    count=s.count('pub fn test_gc_tools_')
    assert count>0
    Path('fast.lsrk').write_text(s.replace('pub fn test_gc_tools_', '@export_abi\npub fn test_gc_tools_'))
    fixed.run(laser,'build','fast.lsrk','--target=wasm32','--dev','--lean','-o','tests.wasm')
    fixed.run('node',oracle/'wasm.mjs',str(count))


def native(subject):
    src=batch(subject)
    count=src.count('pub fn test_gc_tools_')
    assert count>0
    Path('targeted.lsrk').write_text(src)
    data=json.loads(fixed.run(laser,'test','targeted.lsrk','--json'))
    entry,=data['entries']
    assert data['ok'] and data['test_report_version']==2 and data['passed']==count and not data['entry_errors']
    assert entry['path']=='targeted.lsrk' and entry['status']=='complete'
    assert len(entry['tests'])==count and all(x['status']=='passed' for x in entry['tests'])
    return count


def fingerprint(name):
    tsv=home/('mutation-'+name+'.tsv')
    digest=hashlib.sha256()
    digest.update(sp.check_output([laser,'--version']))
    for path in [home/(name+'.lsrk'),*sorted((home/'vendor').rglob('*.lsrk')),
                 *(oracle/f for f in ('fixed.py','vectors.py','filter.py','wasm.mjs','extended.py','owners.sh'))]:
        digest.update(path.read_bytes())
    if name=='detail':
        for path in ('selector.tsv','stock.tsv'): digest.update((oracle/path).read_bytes())
    digest.update(batch(name).encode())
    rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
    assert rows and all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
    return dict(inputs=digest.hexdigest(),results=hashlib.sha256(tsv.read_bytes()).hexdigest(),
                tried=len(rows),refused=sum(r['result']=='refused' for r in rows))


def verify():
    receipt=verify_prior()
    path=home/'owners.json'
    cached=json.loads(path.read_text())
    for name in groups()[1]:
        assert fingerprint(name)==cached[name],name+' needs a new sweep'
        receipt[name]=cached[name]
    return receipt


def test():
    summary={}
    for name in groups()[1]:
        fast(name)
        summary[name]=native(name)
    return summary


if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='verify':
        verify()
    elif mode=='prior':
        verify_prior()
    elif mode=='seal':
        name=sys.argv[2]
        path=home/'owners.json'
        obj=json.loads(path.read_text()) if path.exists() else {}
        obj[name]=fingerprint(name)
        path.write_text(json.dumps(obj,indent=2,sort_keys=True)+'\n')
    elif mode=='fast':
        fast(sys.argv[2])
    elif mode=='native':
        print(native(sys.argv[2]))
    else:
        assert mode=='test'
        print(test())
