"""Install generated bindings as a side crate and replace bodies only in scratch."""
from pathlib import Path
import json, os, shutil, subprocess, re
env=os.environ.copy()
root=Path(env['RUST_TREE'])
s=Path(env['S'])
name=Path.cwd().name
tree=s/'overlay'
game=tree/'game'
if not tree.exists():
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=game/name/'src'
shutil.copytree(root/'game'/name/'src',src,dirs_exist_ok=True)
def body(text,signature,replacement):
    p=text.index('{',text.index(signature))
    end=p+1
    depth=1
    while depth:
        depth+=(text[end]=='{')-(text[end]=='}')
        end+=1
    return text[:p]+'{\n'+replacement+'\n}'+text[end:]
context=globals().copy()
exec(Path('oracle/adapter/install.py').read_text(),context)
dependent=context['dependent']
def invoke(*args):
    subprocess.run(args,cwd=game,env=env,check=True)
invoke('llvm-ar','rcs',s/'libport.a',s/'port.o')
invoke('rustc','--edition=2021','--crate-name','port_ffi','--crate-type','rlib','-O',s/'abi/port.rs','-L',f'native={s}','-l','static=port','-o',s/'libport_ffi.rlib')
env['CARGO_TARGET_DIR']=str(s/'target')
env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={s} --extern port_ffi={s}/libport_ffi.rlib'
stats={}
for package in ['exact-game-'+name,dependent]:
    cmd=['cargo','test','--offline','--locked','-p',package]
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    log=result.stdout+result.stderr
    (s/(package+'.log')).write_text(log)
    if result.returncode:
        print(result.stdout[-1500:]+result.stderr[-1400:])
        raise SystemExit(result.returncode)
    totals=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert totals
    stats[package]=dict(command=' '.join(cmd),passed=sum(int(t[0]) for t in totals),ignored=sum(int(t[2]) for t in totals))
exec(Path("oracle/adapter/examples.py").read_text())
exec(Path("oracle/adapter/delivery.py").read_text())
# Guard against losing an inline test or a #[path] during overlay installation.
expected={'collide':(91,2),'steer':(65,2),'foresight':(11,0)}[name]
actual=stats['exact-game-'+name]
assert (actual['passed'],actual['ignored'])==expected,actual
invoke('diff','-r',root/'game'/name/'tests',game/name/'tests')
print(json.dumps(stats))
