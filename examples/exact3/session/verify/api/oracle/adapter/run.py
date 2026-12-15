"""Build only in the lane scratch tree. The test sources come from the pin."""
from pathlib import Path
import os,shutil,subprocess,re,sys

here=Path(__file__).resolve().parent
lane=Path(os.environ['LANE_ROOT'])
d=Path.cwd()
p=d.name
crate,package,dependent={
    'sv':('session/verify/api','exact-session-verify-api','exact-session-verify'),
    'tc':('toolchain/api','exact-toolchain-api','exact-toolchain'),
    'cv':('contract/certify-validator','contract-certify-validator','contract-certify')
}[p]
root=d/'integration'
if not root.exists():
    shutil.copytree(lane/'rust',root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
base=root/crate
shutil.copytree(lane/'rust'/crate,base,dirs_exist_ok=True)
src=base/'src'
lib=src/'lib.rs'
text=lib.read_text().replace('#![forbid(unsafe_code)]','')
shutil.copy(d/(p+'.rs'),src/'bindings.rs')
with (base/'Cargo.toml').open('a') as manifest:
    manifest.write('\nserde_json = "1"\n')
lock=root/'Cargo.lock'
data=lock.read_text()
a=data.index('dependencies = [',data.index('name = "'+package+'"'))
b=data.index(']',a)
if '"serde_json"' not in data[a:b]:
    lock.write_text(data[:b]+' "serde_json",\n'+data[b:])
(base/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native=DIR");
    println!("cargo:rustc-link-lib=static=LIB");
    println!("cargo:rerun-if-changed=DIR/libLIB.a");
}
'''.replace('DIR',str(d)).replace('LIB',p))
bridge=(here/'call.rs').read_text().replace('PREFIX_run',p+'_run')
def replace(text,name,body):
    start=text.index('{',text.index('fn '+name))+1
    end=text.index('\n    }',start)
    return text[:start]+'\n        '+body+text[end:]

exec((here/'bind.py').read_text())
lib.write_text(text+'\n'+bridge+'\n')
for name in [package,dependent]:
    cmd=['cargo','test','--no-fail-fast','--offline','--locked','-p',name]
    print(' '.join(cmd),flush=True)
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(d/'adapter-target'))
    home=d/'home'
    home.mkdir(exist_ok=True)
    env.update(HOME=str(home),CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
               RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')),CARGO_NET_OFFLINE='true',
               RUST_TEST_THREADS='3')
    if p=='sv' and name==dependent:
        build=['cargo','build','--profile','test','--locked','--offline','-p','exact-cli','--bins']
        print(' '.join(build),flush=True)
        subprocess.run(build,cwd=root,env=env,check=True)
        env['EXACT_SESSION_TEST_PREBUILT']='1'
    result=subprocess.run(cmd,cwd=root,env=env)
    if result.returncode:sys.exit(result.returncode)
