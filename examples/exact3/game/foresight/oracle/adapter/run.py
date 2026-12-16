"""Install generated bindings as a side crate and replace bodies only in scratch."""
from pathlib import Path
import json, os, shutil, subprocess, re
env=os.environ.copy()
root=Path(env['RUST_TREE'])
s=Path(env['S'])
name='foresight'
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
entry='fs_sample_frame'
path=src/'hitstop.rs'
original=path.read_text()
changed,count=re.subn(r'port_ffi::'+entry+r'\([^\n]*?\)\.unwrap\(\)','1.0f32.to_bits()',original)
assert count>0,entry
cmd=baseline+['--lib']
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
    # chronobounce links exact-gpu-metal on macOS. Keep the reference,
    # overlay, consumer, and entry checks active on a host without Metal.
    if package==dependent and os.uname().sysname=='Darwin':
        probe=subprocess.run(['xcrun','--find','metal'],capture_output=True,text=True)
        if probe.returncode:
            stats[package]=dict(command=' '.join(cmd),skipped='xcrun --find metal failed',exit=probe.returncode)
            print(package,'not run:',probe.stderr.strip(),flush=True)
            continue
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    log=result.stdout+result.stderr
    (s/(package+'.log')).write_text(log)
    if result.returncode:
        print(result.stdout[-1500:]+result.stderr[-1400:])
        raise SystemExit(result.returncode)
    stats[package]=dict(command=' '.join(cmd),**totals(log))
# Guard against losing an inline test or a #[path] during overlay installation.
actual=stats['exact-game-'+name]
for key in ('passed','ignored'):
    assert actual[key]==stats['reference'][key],(key,actual,stats['reference'])
invoke('diff','-r',root/'game'/name/'tests',game/name/'tests')
# Exercise public paths absent from the package's own tests. The same
# consumer was compiled against the untouched crate by the oracle driver.
examples=game/name/'examples'
examples.mkdir(exist_ok=True)
client=examples/'port_consumer.rs'
cmd=['cargo','run','--offline','--locked','-p','exact-game-'+name,'--example','port_consumer']
try:
    shutil.copyfile('oracle/consumer.rs',client)
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    (s/'consumer.log').write_text(result.stdout+result.stderr)
    assert result.returncode==0,result.stderr[-1600:]
    assert result.stdout and result.stdout==(s/'consumer.txt').read_text(),result.stdout[:800]
    stats['consumer']=dict(command=' '.join(cmd),matched_lines=len(result.stdout.splitlines()))
finally:
    client.unlink(missing_ok=True)
stats['bindings']=report(s,entries,omissions)
print(json.dumps(stats))
