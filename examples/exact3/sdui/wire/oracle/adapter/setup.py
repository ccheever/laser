"""Build only the two packages under test and their direct path dependencies."""
import os,pathlib,re,shutil
P=pathlib.Path
s=P(os.environ["TMPDIR"])/'integration'
r=P(os.environ['LANE_ROOT'])/'rust'
a=P(__file__).resolve().parent
s.mkdir(exist_ok=True)
(s/'wire').mkdir(exist_ok=True)
(s/'Cargo.toml').write_text('''[workspace]
members=["host","wire","engine"]
resolver="3"
[workspace.package]
version="0.1.0"
license="MIT"
edition="2021"
''')
shutil.copytree(r/'sdui/host',s/'host',dirs_exist_ok=True)
m=(s/'host/Cargo.toml').read_text().replace('../../engine/wire','../engine').replace('../../',str(r)+'/')
(s/'host/Cargo.toml').write_text(m)
shutil.copytree(r/'engine/wire',s/'engine',dirs_exist_ok=True)
with (s/'engine/src/budget.rs').open('a') as f:
    f.write((a/'access.rs').read_text())
(s/'wire/Cargo.toml').write_text(f'''[package]
name="exact-sdui-wire"
version.workspace=true
edition.workspace=true
license.workspace=true
[dependencies]
exact-engine-wire={{path="../engine"}}
[lib]
path="{a}/lib.rs"
[[test]]
name="sdui_wire"
path="{r}/sdui/wire/tests/sdui_wire.rs"
''')
if (a/'Cargo.lock').exists():shutil.copyfile(a/'Cargo.lock',s/'Cargo.lock')
else:shutil.copyfile(r/'Cargo.lock',s/'Cargo.lock')
