from pathlib import Path
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
here=Path(__file__).resolve().parent
src=here.parent
root=Path(os.environ.get("CONTROLS_ROOT",src.parent))
sys.path.insert(0,str(root/'oracle'))
from join import joined, library, import_records
from groups import sources
env=os.environ
work=Path(env['CARGO_TARGET_DIR']).resolve()/'lower_controls'
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
laser=env['LASER']
commands=collections.defaultdict(list)
def run(key,*args,cwd=work,rung=2,refuse=False):
    print(key,flush=True)
    commands[rung].append(' '.join(str(a).replace(str(here),'oracle').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(laser,'laser') for a in args))
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(key+'.log')).write_text(p.stdout)
    if (p.returncode!=0)!=refuse:
        print(p.stdout[-3000:])
        sys.exit(f'{key} exited {p.returncode}')
    return p.stdout

def program():
    prefix=library(syntax=True)+'\n'+'\n'.join(joined(f) for f in sources(root/'tags'))
    shutil.copy(root/'types.lsrk',work)
    return import_records(prefix+'\n'+'\n'.join(joined(f) for f in sources(src))+'\n')

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(s))+'"'

def replay(raw):
    body=(here/'replay.lsrk').read_text()
    for i,line in enumerate(raw.splitlines()):
        s,expected,media=line.split('\t')
        if i%10==0:
            body+=f'\npub fn test_cl_controls_picker_{i}() -> bool:\n  facets no_gc, fuel\n'
        body+=f'  if not cl_controls_replay_picker(s: {lit(s)}, expected: {lit(expected)}, media: {media}): return false\n'
        if i%10==9 or i+1==len(raw.splitlines()): body+='  return true\n'
    return body

def picker(tree):
    overlay=work/'stock'
    if overlay.exists(): shutil.rmtree(overlay)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    examples=overlay/'contract/lower/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy(here/'picker.rs',examples)
    run('cargo','cargo','build','--release','--offline','--locked','-p','contract-lower','--example','picker',cwd=overlay)
    return run('picker',work.parent/'release/examples/picker')

def sha(x): return hashlib.sha256(x).hexdigest()
def main():
    code=program()
    os.chdir(work)
    Path('controls.lsrk').write_text(code)
    verify=run('verify',laser,'verify','controls.lsrk','--lean',rung=1)
    ok,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run('native',laser,'build','controls.lsrk','--release','--lean','--static-lib','libcontrols.a','--emit-abi','abi',rung=1)
    vector=here/'picker.tsv'
    if 'k-only' not in sys.argv:
        tree=Path(env['RUST_TREE']).resolve()
        raw=picker(tree)
        if 'harvest' in sys.argv: vector.write_text(raw)
        assert vector.read_text()==raw
    raw=vector.read_text()
    suite=code+replay(raw)
    Path('suite.lsrk').write_text(suite)
    result=run('parity',laser,'test','suite.lsrk')
    names=re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M)
    print(result[-180:])
    assert f'{len(names)}/{len(names)} passed' in result and '3-arm' in result
    if 'k-only' in sys.argv: return
    Path('fault.lsrk').write_text(suite.replace('token[i]!=42','token[i]!=43'))
    assert 'FAIL test_cl_controls_' in run('fault',laser,'test','fault.lsrk',refuse=True)
    version=subprocess.check_output([laser,'--version'],text=True).strip()
    assert env['K_PIN'] in version
    evidence=dict(host=platform.platform(),pins=dict(exact3=env['EXACT3_PIN'],laser=version),
        rust=subprocess.check_output(['rustc','--version'],text=True).strip(),
        source_sha256=sha(code.encode()),vectors_sha256=sha(raw.encode()),
        rung1=dict(commands=commands[1],approved=ok,residual=total-ok),
        rung2=dict(commands=commands[2],vectors=len(raw.splitlines()),tests=len(names),mutations=1))
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__': main()
