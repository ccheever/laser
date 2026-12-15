from pathlib import Path
import os,shutil
root=Path(os.environ["LANE_ROOT"])
stage=root/"scratch/integration"
stage.mkdir(exist_ok=True)
(stage/"Cargo.toml").write_text("""[workspace]
members=["grants","secrets"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
""")
for name in ["grants","secrets"]:
    shutil.copytree(root/"rust"/name,stage/name,dirs_exist_ok=True)
src=stage/"grants/src"
for p in Path("oracle/adapter").glob("*.rs"):
    file=src/p.name
    old=file.read_text()
    marker="#[cfg(test)]"
    tests=old[old.index(marker):] if marker in old else ""
    file.write_text(p.read_text()+"\n"+tests)
s=(src/"lib.rs").read_text()
a=s.index('{',s.index('pub fn valid_name('))
b=s.index('\n}',a)
s=s[:a+1]+'\n    ffi::gr_valid_name(name.as_bytes()).unwrap()'+s[b:]
s+='\ninclude!(concat!(env!("LANE_ROOT"),"/scratch/native/grants.rs"));\n'
(src/"lib.rs").write_text(s)
shutil.copy(Path('oracle/adapter/Cargo.lock') if Path('oracle/adapter/Cargo.lock').exists() else root/'rust/Cargo.lock',stage/'Cargo.lock')
