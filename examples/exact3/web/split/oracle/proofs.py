import json, re, subprocess, os
from pathlib import Path
from entries import complete

def wasm(run,work):
    path=work/'replay.lsrk'
    names=re.findall(r'^pub fn (test_web_split_\w+)',path.read_text(),re.M)
    exports=[x for name in names for x in ('--wasm-export','laser_'+name)]
    run(os.environ['LASER'],'build',path,'--lean','--release','--target=wasm32',*exports,'-o',work/'tests.wasm')
    # As in laser test, boolean tests pass on true and word tests on 0.
    words=re.findall(r'^pub fn (test_web_split_\w+)\(\) -> u32:',path.read_text(),re.M)
    bools=re.findall(r'^pub fn (test_web_split_\w+)\(\) -> bool:',path.read_text(),re.M)
    assert sorted(names)==sorted(words+bools)
    count=int(run('node','oracle/wasm_tests.mjs',work/'tests.wasm',*words))
    assert count==len(names)>0
    return count

def bypass(work):
    # One independent program per entry, batched by giving each changed
    # function a new name. Only its selected witness calls the mutant.
    src=(work/'websplit.lsrk').read_text()
    replay=(work/'replay.lsrk').read_text()
    tests={name:body for name,body in re.findall(r'^pub fn (test_web_split_\w+)(.*?)(?=^\S|\Z)',replay,re.M|re.S)}
    preamble=replay[replay.index('fn web_split_words'):].split('pub fn test_')[0]
    witnesses={}
    for name,signature in re.findall(r'@export_abi\npub fn (\w+)([^\n]+)',src):
        selected=[(key,body) for key,body in tests.items() if name+'(' in body]
        assert selected,name
        mutant='web_split_skip_'+name
        preamble+=f'\nfn {mutant}{signature}\n\tfacets no_gc, fuel\n\treturn 0\n'
        # A direct call returning zero has to fail for at least one vector.
        for key,body in selected:
            fault=key+'_skip_'+name
            preamble+='\npub fn '+fault+body.replace(name+'(',mutant+'(')+'\n'
        witnesses[name]=[]
    path=work/'bypass.lsrk'
    path.write_text(src+'\n'+preamble)
    cmd=[os.environ['LASER'],'test',path,'--json']
    out=subprocess.run(cmd,capture_output=True,text=True)
    if not out.stdout.startswith('{'): raise RuntimeError(out.stderr[-1200:]+out.stdout[-1200:])
    r=json.loads(out.stdout)
    complete(r,path)
    assert out.returncode and r['failed'] and not r['fuel_exhausted'],r
    for item in r['failures']:
        key,entry=item['test'].split('_skip_')
        witnesses[entry].append(key)
    assert all(witnesses.values()),[n for n,v in witnesses.items() if not v]
    return {k:v[0] for k,v in witnesses.items()}
