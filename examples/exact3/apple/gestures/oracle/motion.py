"""Build the unmodified motion join and exercise Apple's opt-in feature."""
import os,sys,runpy,shutil,subprocess,json,re,hashlib
from pathlib import Path
here=Path.cwd()
vendor=here/'vendor/motion'
provider=here.parents[1]/'motion'
target=Path(os.environ['CARGO_TARGET_DIR'])
work=target/'apple-gesture-motion'
work.mkdir(exist_ok=True)
src=Path(os.environ['RUST_TREE'])
tree=work/'exact'
abi=work/'abi'
abi.mkdir(exist_ok=True)
record=dict(compiler=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'])
for key in ['join',*(vendor/'join').read_text().splitlines()]:
    assert (vendor/key).read_bytes()==(provider/key).read_bytes(),key
if tree.exists():shutil.rmtree(tree)
shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
subprocess.run(['bash','./check.sh','build'],check=True)
os.chdir(provider)
sys.path.insert(0,str(provider/'oracle'))
# Reuse the published module mapping, declarations and adapter transport.
# Select only the integration setup, with all outputs redirected to scratch.
mod={}
body=Path('oracle/check.py').read_text().split('\ntry:\n    main()',1)[0]
exec(compile(body,'oracle/check.py','exec'),mod)
from schemas import separate
joined='\n'.join((vendor/name).read_text() for name in (vendor/'join').read_text().splitlines())+'\n'
record['motion_sha256']=hashlib.sha256(joined.encode()).hexdigest()
code,used=separate(joined,work)
k=work/'motion.lsrk'
k.write_text(code)
subprocess.run([os.environ['LASER'],'build',k,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libmotion.a'],check=True)
subprocess.run(['rustc','-O','--edition=2021','--crate-name','laser_motion','--crate-type','rlib',abi/'motion.rs','-Lnative='+str(abi),'-lstatic=motion','--out-dir',abi],check=True)
mod['report']['rung1']['module_sha256']=['motion.lsrk','schema.lsrk']
flags={}
mod.update(d=work,abi=abi,workspace=lambda name:tree,bench=True,timings=flags.update)
def test(label):
    args=['cargo','test','--offline','--locked','--target-dir',work/'target','-p','exact-apple-session','--features','gestures','--lib']
    log=work/(label+'.log')
    with log.open('w') as f:
        p=subprocess.run(args,cwd=tree,env=dict(os.environ,**flags),stdout=f,stderr=subprocess.STDOUT)
    result=log.read_text()
    if p.returncode: print(result[-2600:],flush=True)
    p.check_returncode()
    cases=sorted(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',result,re.M))
    assert len(cases)==int(re.search(r'test result: ok. (\d+) passed',result)[1])
    assert sum(x.startswith('gestures::') for x in cases)>=3
    record[label]=cases
    print(label,len(cases),flush=True)
# Compute the same external crate settings for both builds.
flags['RUSTFLAGS']=f'-Ldependency={abi} --extern=laser_motion={abi}/liblaser_motion.rlib -Cmetadata='+hashlib.sha256((abi/'libmotion.a').read_bytes()+(abi/'motion.rs').read_bytes()).hexdigest()
flags['RUSTDOCFLAGS']=flags['RUSTFLAGS']
test('stock')
mod['integrate']()
unit=target/'apple-unit-gestures'
with (tree/'apple/src/lib.rs').open('a') as f:
    f.write(f'\n#[allow(dead_code,unused_imports)] #[path="{unit}/abi/unit.rs"] mod k_gestures;\n')
(tree/'apple/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(unit)+'");println!("cargo:rustc-link-lib=static=apple_gestures");}\n')
runpy.run_path(str(here/'oracle/unit.py'))['install'](tree/'apple')
test('adapted')
assert record['adapted']==record['stock']
(here/'motion-evidence.json').write_text(json.dumps(record,indent=2)+'\n')
