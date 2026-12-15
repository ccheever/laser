from pathlib import Path
import shutil,os,json
root=Path(os.environ['LANE_ROOT'])/'rust'
dirs=['diag','num','engine/stdlib','engine/style/api','engine/wire','cli/op']
for d in dirs: shutil.copytree(root/d,d,dirs_exist_ok=True)
t=(root/'Cargo.toml').read_text()
Path('Cargo.toml').write_text('[workspace]\nmembers='+json.dumps(dirs)+'\nresolver="2"\n'+t[t.index('[workspace.package]'):t.index('# ibex3')]+t[t.index('[profile.release]'):t.index('# The wasm')])
shutil.copy(root/'Cargo.lock','.')
for name,d in zip(['wire','stdlib','style','op'],[dirs[4],dirs[2],dirs[3],dirs[5]]):
    p=Path('bench_'+name)
    p.mkdir(exist_ok=True)
    (p/'src').mkdir(exist_ok=True)
    (p/'src/main.rs').write_text('fn main() {}')
    (p/'Cargo.toml').write_text(f'''[package]
name="bench_{name}"
version="0.1.0"
edition="2021"
[dependencies]
exact-engine-wire={{path="../engine/wire"}}
exact-stdlib={{path="../engine/stdlib"}}
exact-style-api={{path="../engine/style/api"}}
exact-op={{path="../cli/op"}}
exact-diag={{path="../diag"}}
serde_json="1"
''')
    dirs.append(str(p))
Path('Cargo.toml').write_text(Path('Cargo.toml').read_text().replace('members=', 'members=').replace(']\nresolver',', "bench_wire", "bench_stdlib", "bench_style", "bench_op"]\nresolver'))
