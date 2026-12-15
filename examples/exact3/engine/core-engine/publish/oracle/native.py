"""Run the native-column row pair cases on the same immutable bridge as check.sh."""
import os, json, hashlib
from pathlib import Path as P
from adapter.install import patch, package
from integrate import suite
from run import source_code, work, rust, abi, laser, run

tree=work/'tree'
for name in ['publish','publisher']:
    path=package/f'src/{name}.rs'
    assert (tree/path).read_text()==patch(name,(rust/path).read_text())
source=source_code()
assert source==(work/'publish.lsrk').read_text()
assert (abi/'publish.rs').read_bytes()==(tree/package/'publish-k/lib.rs').read_bytes()
os.environ['PUBLISH_ABI']=str(abi)
os.environ['RUSTFLAGS']='--cfg exact_native --cfg exact_typography'
info=dict(compiler=run(laser,'--version').strip(),rustc=run('rustc','--version').strip(),
          exact3=os.environ['EXACT3_PIN'],flags=os.environ['RUSTFLAGS'],
          sha256=hashlib.sha256(source.encode()).hexdigest())
args=['--target-dir',str(work/'native-build'),'-p','exact-core-engine','--test','row_pairs']
info['row_pairs']=suite(tree,work,'native_pairs',args)
if info['row_pairs']['exit']==0:
    info['ignored']=suite(tree,work,'native_ignored',args+['--','--ignored'])
P('native.json').write_text(json.dumps(info,indent=2)+'\n')
assert info['row_pairs']['passed']==3 and info['ignored']['passed']==1
