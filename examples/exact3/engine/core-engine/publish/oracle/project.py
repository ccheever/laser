"""Exercise the landed projection bridge together with publication."""
import hashlib, json, os, sys
from pathlib import Path as P
from adapter.install import install, tree_copy, package
from integrate import suite
from run import build_view, source_code, work, rust, abi, laser, run

engine=P(os.environ.get('CE_ENGINE_ROOT','..')).resolve()
sys.path.insert(0,str(engine))
from joint import project

root=engine/'projection'
parts=[source_code()]
for name in (root/'join.list').read_text().splitlines():
    if name.startswith('vendor/'):
        assert P(name).read_bytes()==(root/name).read_bytes()
    else:
        parts.append('\n'.join(line for line in (root/name).read_text().splitlines()
                               if not line.startswith('from "'))+'\n')
source='\n'.join(parts)
path=work/'publish.lsrk'
path.write_text(source)
run(laser,'build',path,'--owner','CePublishQueue','--lean','--release',
    '--emit-abi',abi,'--static-lib',abi/'libpublish.a')
build_view(parts[0])
# The projection group's image store has its own persistent session.
sizes=work/'sizes.lsrk'
sizes.write_text((root/'intrinsics.lsrk').read_text().replace('@export_abi\n',''))
run(laser,'build',sizes,'--owner','CeProjectionSizes','--lean','--release',
    '--emit-abi',abi,'--static-lib',abi/'libsizes.a')
ledger=work/'ledger.lsrk'
ledger.write_text(source.replace('@export_abi\n',''))
run(laser,'build',ledger,'--owner','CeProjectionEpoch','--lean','--release',
    '--emit-abi',abi,'--static-lib',abi/'libledger.a')
tree=tree_copy(rust,work)
install(rust,tree,abi)
dep=tree/package/'publish-k'
with (dep/'lib.rs').open('a') as f:
    f.write('\npub mod sizes {\n'+(abi/'sizes.rs').read_text()+'\n}\n')
    f.write('\npub mod ledger {\n'+(abi/'ledger.rs').read_text()+'\n}\n')
build=dep/'build.rs'
build.write_text(build.read_text().replace('fn main(){','''fn main(){
        println!("cargo:rustc-link-lib=static=ledger");
        println!("cargo:rerun-if-changed={}/libledger.a",env!("PUBLISH_ABI"));
        println!("cargo:rustc-link-lib=static=sizes");
        println!("cargo:rerun-if-changed={}/libsizes.a",env!("PUBLISH_ABI"));'''))
src=tree/package/'src'
project(engine,src,rust/package/'src')
info=dict(compiler=run(laser,'--version').strip(),sha256=hashlib.sha256(source.encode()).hexdigest())
for label,args in [('library',['--lib','--','kept_tests::','publisher::']),
                   ('row_pairs',['--test','row_pairs']),
                   ('ignored_pairs',['--test','row_pairs','--','--ignored'])]:
    item=suite(tree,work,label,['-p','exact-core-engine',*args],projection=True)
    assert item['exit']==0 and item['passed']
    projected=[case for case,ops in item['observed'].items() if 'ce_projection_flags' in ops]
    assert projected, label
    info[label]=dict(passed=item['passed'],projected=projected,
                     trace_omissions_rejected=item['trace_omissions_rejected'])
(work/'projection.json').write_text(json.dumps(info,indent=2)+'\n')
