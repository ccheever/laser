"""Build only a facade over the generated native ABI. Keep all tests at their pin."""
from pathlib import Path
import os, shutil
root=Path(os.environ['S'])/'adapter'
src=Path(os.environ['R'])/'src'
home=Path(__file__).parent
for pkg in ['eval','data']:
    (root/pkg).mkdir(exist_ok=True,parents=True)
(root/'Cargo.toml').write_text('[workspace]\nmembers=["eval","data"]\nresolver="2"\n')
manifest=Path('oracle/Cargo.toml').read_text().split('[[bin]]')[0]
manifest=manifest.replace('ce-oracle','exact-core-eval').replace('0.1.0','0.1.1').replace('exact-core-eval={path="../../rust/engine/core-eval"}','exact-core-route={path="../../rust/engine/core-route"}')
(root/'eval/Cargo.toml').write_text(manifest.replace('../../rust','../../../rust')+'[lib]\npath="lib.rs"\n')
data=(src.parents[1]/'core-data/Cargo.toml').read_text()
data=data.replace('version.workspace = true','version="0.1.0"').replace('edition.workspace = true','edition="2021"').replace('license.workspace = true','').replace('"../../','"../../../rust/').replace('"../core"','"../../../rust/engine/core"').replace('"../core-eval"','"../eval"')
(root/'data/Cargo.toml').write_text(data+'\n[lib]\npath="../../../rust/engine/core-data/src/lib.rs"\n')
for filename in ['Cargo.lock','eval/build.rs']:
    path=home/Path(filename).name
    if path.exists(): shutil.copy(path,root/filename)
decl=(src/'lib.rs').read_text().splitlines(True)
harvest=Path('oracle/harvest.rs').read_text()
with (root/'eval/lib.rs').open('w') as out:
    out.write('extern crate alloc;\n')
    for a,z in [(33,33),(42,159),(340,446),(458,470)]:
        out.writelines(decl[a-1:z])
    out.write(harvest[harvest.index('fn word'):harvest.index('fn vecrow')])
    out.write(harvest[harvest.index('fn enc('):harvest.index('mod strings_observer')])
    out.write(Path('oracle/route.rs').read_text())
    out.write((home/'bridge.rs').read_text())
    for mod in ['strings','lists','expressions']:
        out.write('pub mod '+mod+' {\n')
        out.write((home/(mod+'.rs')).read_text())
        original=(src/(mod+'.rs')).read_text()
        out.write(original[original.index('#[cfg(test)]'):])
        out.write('}\n')
