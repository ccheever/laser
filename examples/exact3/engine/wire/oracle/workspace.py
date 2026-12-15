"""Build a private package closure without resolving unrelated Git dependencies."""
from pathlib import Path
import shutil,os,json,re,sys
root=Path(os.environ['RUST_TREE'])
name=sys.argv[1]
paths=dict(wire='engine/wire',stdlib='engine/stdlib',style='engine/style/api',op='cli/op')
d=paths[name]
dirs=[d]
if name=='op':dirs+=['diag']
if name=='stdlib':dirs+=['num']
if len(sys.argv)>2:
    dirs+=dict(wire=['model','data/actor-api'],
        stdlib=['contract/types','contract/syntax','motion','color','plan','route','location'],
        op=['cli/governs','piece-table'],style=['session/host','diag','engine/api','model','location','scene','kernel/schema','num'])[name]
for folder in dirs:
    shutil.copytree(root/folder,folder,dirs_exist_ok=True)
    if folder in ('route','engine/api','scene'):
        # Its own dev dependencies would bring the entire compiler into the test.
        p=Path(folder)/'Cargo.toml'
        p.write_text(p.read_text().split('[dev-dependencies]')[0])
if len(sys.argv)==2:
    p=Path('bench_'+name)
    (p/'src').mkdir(exist_ok=True,parents=True)
    (p/'src/main.rs').write_text('fn main() {}')
    package=dict(wire='exact-engine-wire',stdlib='exact-stdlib',style='exact-style-api',op='exact-op')[name]
    deps=f'{package}={{path="../{d}"}}\nserde_json="1"\n'
    if name=='wire':
        shutil.copy(root/'engine/wire/build.rs',p/'src/table.rs')
        deps+='toml="1"\n[[bin]]\nname="table_oracle"\npath="src/table.rs"\n'
    if name=='op':deps+='exact-diag={path="../diag"}\n'
    (p/'Cargo.toml').write_text(f'[package]\nname="bench_{name}"\nversion="0.1.0"\nedition="2021"\n[dependencies]\n'+deps)
    dirs.append(str(p))
t=(root/'Cargo.toml').read_text()
Path('Cargo.toml').write_text('[workspace]\nmembers='+json.dumps(dirs)+'\nresolver="2"\n'+t[t.index('[workspace.package]'):t.index('# ibex3')]+t[t.index('[profile.release]'):t.index('# The wasm')])
shutil.copy(root/'Cargo.lock','.')
