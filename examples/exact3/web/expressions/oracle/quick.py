import os,json,shutil,subprocess
from pathlib import Path
env=os.environ
import sys
from inject import inject
generated='generated' in sys.argv
controls='controls' in sys.argv
focused='focused' in sys.argv
orig=Path(env['RUST_TREE']).resolve()
work=Path(env['TMPDIR'])/'observed'
d=work/'reference' if focused else Path(env['TMPDIR'])/'quick'
src=d/'web/src'
if focused:
    from focused import stage,verify
    stage(work,src,orig)
else:
    src.mkdir(parents=True,exist_ok=True)
    for parent,target,skip in [(orig,d,{'web'}),(orig/'web',src.parent,{'src'}),
                               (orig/'web/src',src,{'dataset.rs','expr.rs'})]:
        for path in parent.iterdir():
            if path.name not in skip and not (target/path.name).is_symlink():
                (target/path.name).symlink_to(path)
    for name in ['dataset.rs','expr.rs']:
        assert not (src/name).is_symlink()
        shutil.copyfile(orig/'web/src'/name,src/name)
    inject(src)
root=Path(env['CARGO_TARGET_DIR'])/'debug/build'
finger=next(root.glob('exact-static-web/*/fingerprint/test-lib-exact_static_web.json'))
out=next(root.glob('exact-static-web/*/out/reader.wasm')).parent
args=['rustc','--edition=2021','--test','--crate-name','exact_static_web',str(src/'lib.rs'),'-o',str(d/'harvest')]
dirs=set()
for sub in root.glob('*/*/out'):
 if list(sub.glob('*.rlib')) or list(sub.glob('*.so')): dirs.add(sub)
for sub in dirs:args.extend(['-L','dependency='+str(sub)])
for _,name,_,h in json.loads(finger.read_text())['deps']:
 if name=='build_script_build': continue
 matches=[p for sub in dirs for p in sub.glob('lib'+name+'-*') if p.suffix=='.rlib']
 if len(matches)!=1:
  for p in matches:
   fp=p.parent.parent/'fingerprint'/('lib-'+name)
   if fp.exists() and int.from_bytes(bytes.fromhex(fp.read_text()),'little')==h:
    matches=[p];break
 if len(matches)!=1:raise RuntimeError((name,matches))
 if matches:args.extend(['--extern',name+'='+str(matches[0])])
env.update(OUT_DIR=str(out),CARGO_MANIFEST_DIR=str(src.parent),CARGO_PKG_VERSION='0.1.0',EXPR_VECTORS=str(d/'actual.tsv'))
if generated or controls:
    from inject import generate
    generate(src)
    work=Path(env['TMPDIR'])/'webjoin'
    env.update(BINDINGS=str(work/'webjoined.rs'), EXPR_COUNTS=str(work/'generated.json'))
    if generated: subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','expr_k','-O',
        '-L','native='+str(work),'-l','static=webjoined','oracle/adapter/lib.rs','-o',work/'libexpr_k.rlib'],check=True)
if focused or generated or controls: args.extend(['--extern','expr_k='+str(work/'libexpr_k.rlib'),'-L','native='+str(work)])
subprocess.run(args,check=True,env=env)
if controls: sys.exit(0)
if focused:
    verify(d)
    sys.exit(0)
subprocess.run([d/'harvest','web_expressions_generated' if generated else 'web_expressions_harvest'],check=True,env=env)
