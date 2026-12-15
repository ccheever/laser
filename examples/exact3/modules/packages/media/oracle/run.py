"""Common audit driver for the four sibling packages."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root=Path.cwd()
name=root.name
pkg='exact-pkg-'+name
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target / ('audit_'+name)
work.mkdir(parents=True,exist_ok=True)
tree=work/'exact'
rust=Path(os.environ['RUST_TREE']).resolve()
env=dict(os.environ,TMPDIR=str(work))
laser=env['LASER']
if not shutil.which("wasm-ld"):
    bindir=Path(subprocess.check_output(["rustc","--print","target-libdir"],text=True).strip()).parent/"bin/gcc-ld"
    version=re.search(r'version (\d+)',subprocess.check_output(['clang','--version'],text=True))[1]
    wrapper=work/('wasm-ld-'+version)
    wrapper.write_text('#!/usr/bin/env python3\nimport os,sys\nos.execv('+repr(str(bindir/'wasm-ld'))+', ["wasm-ld"]+sys.argv[1:])\n')
    wrapper.chmod(0o755)
    env["PATH"]+=os.pathsep+str(work)+os.pathsep+str(bindir)
evidence=dict(host=platform.platform(),rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
bench=sys.argv[1:]==['bench']
if not bench: Path('evidence.json').unlink(missing_ok=True)

def run(*args,cwd=work,refuse=False):
    cmd=shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK')
    stage['commands'].append(cmd)
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=env)
    if refuse and r.returncode and '"failed"' in r.stdout:
        count=json.loads(r.stdout)['failed']
        if count: return count
    if r.returncode or refuse: raise RuntimeError(cmd+'\n'+r.stderr[-3000:]+r.stdout[:1600])
    return r.stdout

def cargo(action,*args):
    return run('cargo',action,'--offline','--locked','-p',pkg,*args,cwd=tree)

stage=evidence['rung1']=dict(commands=[])
body='\n'.join(Path(f+'.lsrk').read_text() for f in Path('order').read_text().split())
body=re.sub('^from .*','',body,flags=re.M)
(work/'corepkg.lsrk').write_text(body)
run(laser,'build','corepkg.lsrk','--lean','--release','--emit-abi',work,'--static-lib','libcorepkg.a')
proof=json.loads(run(laser,'verify','corepkg.lsrk','--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build','corepkg.lsrk','--lean','--release','--target=wasm32','-o','pkg.wasm')
stage=evidence['rung2']=dict(commands=[])
if tree.exists(): shutil.rmtree(tree)
shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['.git','target'] if Path(p)==rust else [])
crate=tree/'modules/packages'/name
examples=crate/'examples'
examples.mkdir(exist_ok=True)
shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
raw=cargo('run','-q','--example','vectors')
Path('oracle/vectors.txt').write_text(raw)
tests={m[1]:m[0] for m in re.finditer(r'pub fn test_(\w+).*?(?=pub fn test_|\Z)',raw,re.S)}
assert len(tests)>0
(work/'replay.lsrk').write_text(body+'\n'+raw)
v=json.loads(run(laser,'test','replay.lsrk','--json'))
assert v['ok'] and v['passed']==len(tests)
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
stage.update(arms=v['arms'],passed=v['passed'],refused={})
for line in Path('oracle/mutations').read_text().splitlines():
    key,old,new=line.split('\t')
    assert old in body,old
    (work/'mutant.lsrk').write_text(body.replace(old,new,1)+'\n'+tests[key])
    stage['refused'][old]=run(laser,'test','mutant.lsrk','--json',refuse=True)
print(name,len(tests),'tests,',len(stage['refused']),'mutations refused',flush=True)
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
