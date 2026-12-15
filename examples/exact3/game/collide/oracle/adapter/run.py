"""Install generated bindings as a side crate and replace bodies only in scratch."""
from pathlib import Path
import json, os, shutil, subprocess, re
env=os.environ.copy()
root=Path(env['RUST_TREE'])
s=Path(env['S'])
name='collide'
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
from witness import check_overlay, instrument, report
entries, omissions = check_overlay(game/name, root/'game'/name)
instrument(s, entries, invoke)
invoke('rustc','--edition=2021','--crate-name','port_ffi','--crate-type','rlib','-O',s/'abi/port.rs','-L',f'native={s}','-l','static=port','-o',s/'libport_ffi.rlib')
env['CARGO_TARGET_DIR']=str(s/'target')
env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={s} --extern port_ffi={s}/libport_ffi.rlib'
def totals(log):
    rows=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert rows and all(int(failed)==0 for _,failed,_ in rows),log[-1200:]
    return dict(passed=sum(int(x) for x,_,_ in rows),ignored=sum(int(x) for _,_,x in rows))

package='exact-game-'+name
baseline=['cargo','test','--offline','--locked','-p',package]
result=subprocess.run(baseline,cwd=root/'game',capture_output=True,text=True)
(s/'reference.log').write_text(result.stdout+result.stderr)
if result.returncode: raise RuntimeError(result.stdout[-600:]+result.stderr[-1300:])
stats={'reference':dict(command=' '.join(baseline),**totals(result.stdout))}

# Negative control. A successful build with the chosen entry bypassed must
# actually fail a Rust test. A compiler or infrastructure error is not evidence.
entry='co_pair'
path=src/'pair.rs'
original=path.read_text()
changed,count=re.subn(r'port_ffi::'+entry+r'\([^\n]*?\)\.unwrap\(\)','0u32',original)
assert count>0,entry
cmd=baseline+['--test', 'collide']
try:
    path.write_text(changed)
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    (s/'skip-k.log').write_text(result.stdout+result.stderr)
    failures=sum(map(int,re.findall(r'test result: FAILED[.] \d+ passed; (\d+) failed',result.stdout)))
    assert result.returncode and failures>0,(entry,result.stdout[-900:],result.stderr[-1000:])
    stats['skip_k']=dict(command=' '.join(cmd),entry=entry,calls_removed=count,failed=failures,exit=result.returncode)
finally:
    path.write_text(original)
# Exclude the reference and the deliberately failing control from coverage.
(s/'entries.log').write_text('')
env['PORT_ENTRY_LOG']=str(s/'entries.log')
for package in ['exact-game-'+name,dependent]:
    cmd=['cargo','test','--offline','--locked','-p',package]
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    log=result.stdout+result.stderr
    (s/(package+'.log')).write_text(log)
    if result.returncode:
        print(result.stdout[-1500:]+result.stderr[-1400:])
        raise SystemExit(result.returncode)
    stats[package]=dict(command=' '.join(cmd),**totals(log))
exec(Path("oracle/adapter/ignored.py").read_text())
exec(Path("oracle/adapter/delivery.py").read_text())
# Guard against losing an inline test or a #[path] during overlay installation.
actual=stats['exact-game-'+name]
for key in ('passed','ignored'):
    assert actual[key]==stats['reference'][key],(key,actual,stats['reference'])
invoke('diff','-r',root/'game'/name/'tests',game/name/'tests')
# Facet is crate-private. Compile a separate probe only after both original
# test suites have completed. Restore the reviewed source even on failure.
lib=src/'lib.rs'
saved=lib.read_text()
cmd=['cargo','test','--offline','--locked','-p','exact-game-collide',
     '--lib','--','--exact','port_marker_probe','--nocapture']
try:
    lib.write_text(saved+'\n'+Path('oracle/marker.rs').read_text()+
                   '\n#[test] fn port_marker_probe(){println!("PORT_MARKER={}",marker_and_wire());}\n')
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    (s/'marker.log').write_text(result.stdout+result.stderr)
    assert result.returncode==0,result.stderr[-1600:]
    expected=(s/'consumer.txt').read_text().strip()
    assert expected and 'PORT_MARKER='+expected in result.stdout.splitlines(),result.stdout[-1000:]
    stats['marker']=dict(command=' '.join(cmd),**totals(result.stdout))
finally:
    lib.write_text(saved)
stats['bindings']=report(s,entries,omissions)
print(json.dumps(stats))
