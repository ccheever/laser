"""Check additional Apple feature paths in a disposable Cargo workspace."""
from pathlib import Path
import shutil,sys,subprocess,re,json,os,runpy
root=Path.cwd()
name=sys.argv[1]
assert name in ('calls','canvas')
target=Path(os.environ['CARGO_TARGET_DIR'])
tree=target/('apple-extra-'+name)/'exact'
src=Path(os.environ['RUST_TREE'])
if tree.exists():shutil.rmtree(tree)
shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
features,tests,opts=(
    ('canvas-draw',['--lib','--','canvas::session_inputs_tests','min_content_shapes_each_word_once'],['exact_native','exact_canvas_draw','exact_apple_canvas','exact_canvas_field_events'])
    if name=='canvas' else ('ibex-carrier,app-modules',['--test','ibex_carrier'],[]))
args=['cargo','test','--offline','--locked','--target-dir',str(tree.parent/'target'),'-p','exact-apple-session','--features',features,*tests]
env=dict(os.environ,RUSTFLAGS=' '.join('--cfg '+k for k in opts))
data=dict(compiler=env['K_PIN'],rust_pin=env['EXACT3_PIN'],flags=env['RUSTFLAGS'],args=args[:4]+args[6:])
for state in ['stock','adapted']:
    if state=='adapted':
        subprocess.run(['bash','./check.sh','build'],cwd=root/name,check=True)
        unit=target/('apple-unit-'+name)
        with (tree/'apple/src/lib.rs').open('a') as f:
            f.write(f'\n#[allow(dead_code,unused_imports)] #[path="{unit}/abi/unit.rs"] mod k_{name};\n')
        (tree/'apple/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(unit)+'");println!("cargo:rustc-link-lib=static=apple_'+name+'");}\n')
        runpy.run_path(str(root/name/'oracle/unit.py'))['install'](tree/'apple')
    log=tree.parent/(state+'.log')
    with log.open('w') as f:
        p=subprocess.run(args,env=env,cwd=tree,stdout=f,stderr=subprocess.STDOUT)
    result=log.read_text()
    data[state]=dict(exit=p.returncode,passed=sorted(re.findall(r'^test (\S+) \.\.\. ok$',result,re.M)),
                     failed=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',result,re.M)))
    print(state,data[state],flush=True)
    if p.returncode:print(result[-1750:],flush=True)
    for test in (src/'apple/tests').glob('*.rs'):
        assert (tree/'apple/tests'/test.name).read_bytes()==test.read_bytes()
(root/name/'feature-evidence.json').write_text(json.dumps(data,indent=2)+'\n')
assert data['stock']==data['adapted'] and data['stock']['exit']==0
assert len(data['stock']['passed'])>=(3 if name=='canvas' else 5)
