import os,json,shutil,subprocess
from pathlib import Path
env=os.environ
d=Path(env['TMPDIR'])/'quick'
d.mkdir(exist_ok=True)
orig=Path(env['RUST_TREE'])
src=d/'web/src'
src.mkdir(parents=True,exist_ok=True)
for path in orig.iterdir():
 if path.name!='web' and not (d/path.name).exists(): (d/path.name).symlink_to(path)
for path in (orig/'web').iterdir():
 if path.name!='src' and not (src.parent/path.name).exists(): (src.parent/path.name).symlink_to(path)
for path in (orig/'web/src').iterdir():
 if path.name not in ['dataset.rs','expr.rs'] and not (src/path.name).exists(): (src/path.name).symlink_to(path)
for name in ['dataset.rs','expr.rs']: shutil.copyfile(orig/'web/src'/name,src/name)
import sys
sys.path.insert(0,'oracle')
from inject import inject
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
 if len(matches)!=1:print('check',name,matches,flush=True)
 if matches:args.extend(['--extern',name+'='+str(matches[0])])
env.update(OUT_DIR=str(out),CARGO_MANIFEST_DIR=str(src.parent),CARGO_PKG_VERSION='0.1.0',EXPR_VECTORS=str(d/'actual.tsv'))
subprocess.run(args,check=True,env=env)
subprocess.run([d/'harvest','web_expressions_harvest'],check=True,env=env)
