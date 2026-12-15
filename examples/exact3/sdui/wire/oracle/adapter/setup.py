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

# Reuse data declarations verbatim, never impl blocks or functions.
skip={'StylePresetTable','WidgetGraphMutableState','WidgetCellGraph','StreamDecoder','PushStreamDecoder'}
with (s/'decls.rs').open('w') as f:
    for source in sorted((r/'sdui/wire/src').glob('*.rs')):
        text=source.read_text()
        for decl in re.findall(r'(?ms)^pub const [A-Z_0-9]+: .*?;\n',text):
            f.write(decl)
        for decl,name in re.findall(r'(?ms)^((?:#\[[^\n]+\]\n)*pub (?:struct|enum|trait) (\w+)(?:;| \{\n.*?^\}))',text):
            if name in skip:continue
            f.write(decl+'\n')
            if name=='WireError':
                tags=re.findall(r'^    (\w+),',decl,re.M)
                f.write('const ERRORS:&[WireError]=&['+','.join('WireError::'+x for x in tags)+'];\n')
            if '#[repr(u8)]' in decl:
                tags=re.findall(r'^    (\w+) = (\d+),',decl,re.M)
                body='k::sw_kind_tag(x.into())' if name=='NodeKind' else f'k::sw_tag(x.into(),{len(tags)})'
                arms=','.join(f'{v}=>Some(Self::{t})' for t,v in tags)
                f.write(f'impl {name} {{pub fn from_tag(x:u8)->Option<Self>{{match {body}.unwrap(){{{arms},_=>None}}}}}}\n')
