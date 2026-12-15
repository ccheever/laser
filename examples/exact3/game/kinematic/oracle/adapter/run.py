"""Overlay an independent workspace. Only functions explicitly replaced call K."""
import json,os,re,shutil,subprocess
from pathlib import Path
here=Path.cwd()
lane=Path(os.environ['LANE_ROOT'])
s=Path(os.environ['S'])
root=s/'overlay'
game=root/'game'
name=here.name
pkg,dependent={'id-pass':('id-pass','playtest'),'kinematic':('physics-kinematic','physics-core'),'player':('audio-player','web-sounding')}[name]
def run(*args,cwd=here):
    r=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if r.returncode:
        print(r.stdout[-5000:])
        raise SystemExit(r.returncode)
    return r.stdout
if not (game/'Cargo.lock').is_file():
    root.mkdir(exist_ok=True)
    for part in ['apple','android','gpu','game']:
        run('cp','-cR',lane/'rust'/part,root)
base=lane/'rust/game'/name
target=game/name
# Generated unsafe imports live in a separate binding crate. The consumers
# keep forbid(unsafe_code). Only this local path edge changes in the lock.
ffi=target/'bindings'
ffi.mkdir(exist_ok=True)
(ffi/'Cargo.toml').write_text('[package]\nname="laser-k"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="port.rs"\n')
shutil.copy(s/'abi/port.rs',ffi)
run('ar','rcs',ffi/'liblaser_port.a',s/'port.o')
(ffi/'build.rs').write_text('fn main(){println!("cargo:rerun-if-changed=liblaser_port.a");println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));println!("cargo:rustc-link-lib=static=laser_port");}')
(target/'Cargo.toml').write_text((base/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\nlaser-k = {path="bindings"}'))
lock=(base.parent/'Cargo.lock').read_text()
pos=lock.index('dependencies = [',lock.index(f'name = "exact-game-{pkg}"'))+len('dependencies = [')
(game/'Cargo.lock').write_text(lock[:pos]+'\n "laser-k",'+lock[pos:]+'\n[[package]]\nname = "laser-k"\nversion = "0.0.0"\n')
def replace(text,needle,body):
    i=text.index('{',text.index(needle))
    j=i+1
    depth=1
    while depth:
        depth+=(text[j]=='{')-(text[j]=='}')
        j+=1
    return text[:i+1]+'\n'+body+'\n'+text[j-1:]
def patch(file,changes):
    text=(base/'src'/file).read_text()
    for needle,body in changes.items():
        text=replace(text,needle,body)
    (target/'src'/file).write_text(text)
exec(Path('oracle/adapter/patch.py').read_text())
results={}
for package in [pkg,dependent]:
    cmd=['cargo','test','--offline','--locked','-p','exact-game-'+package]
    if package=='audio-player':cmd+=['--features','music']
    result=run(*cmd,cwd=game)
    (s/(package+'.log')).write_text(result)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',result)
    assert counts and sum(int(a) for a,b in counts)
    results[package]=dict(command=' '.join(cmd),passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))
print(json.dumps(results))
