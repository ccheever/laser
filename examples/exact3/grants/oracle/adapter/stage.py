from pathlib import Path
import os,shutil
root=Path(os.environ["RUST_TREE"])
stage=Path(os.environ["GR_WORK"])/"integration"
stage.mkdir(parents=True,exist_ok=True)
(stage/"Cargo.toml").write_text("""[workspace]
members=["grants","secrets"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
""")
for name in ["grants","secrets"]:
    shutil.copytree(root/name,stage/name,dirs_exist_ok=True)
src=stage/"grants/src"
for p in Path("oracle/adapter").glob("*.rs"):
    file=src/p.name
    old=file.read_text()
    marker="#[cfg(test)]"
    tests=old[old.index(marker):] if marker in old else ""
    file.write_text(p.read_text()+"\n"+tests)
s=(src/"lib.rs").read_text()
def forward(signature,call):
    global s
    a=s.index('{',s.index(signature))
    indent='    ' if signature!='pub fn valid_name(' else ''
    b=s.index('\n'+indent+'}',a)
    s=s[:a+1]+'\n'+indent+'    '+call+s[b:]
forward('pub fn valid_name(', 'ffi::gr_valid_name(name.as_bytes()).unwrap()')
forward('pub fn new(path:', 'views::prefix(path)')
forward('pub fn covers(', 'views::prefix(path).is_some_and(|p|ffi::gr_covers(views::raw(self).as_bytes(),views::raw(&p).as_bytes()).unwrap())')
forward('fn fmt(&self,', 'f.write_str(&views::display(self))')
forward('pub fn map_fs(', 'views::map(self, resolve)')
forward('pub fn permits(', 'views::permits(self, operation)')
forward('pub fn parse(spec:', 'views::parse(spec)')
for name,tag in [('readable_env',5),('kept_secrets',7),('kv_scopes',8)]:
    forward('pub fn '+name+'(',f'views::projection(self, {tag})')
s+='\nmod views {\n'+Path("oracle/adapter/views.inc").read_text()+'\n}\n'
s+='\ninclude!(concat!(env!("GR_WORK"),"/native/grants.rs"));\n'
(src/"lib.rs").write_text(s)
shutil.copy(Path('oracle/adapter/Cargo.lock') if Path('oracle/adapter/Cargo.lock').exists() else root/'Cargo.lock',stage/'Cargo.lock')

examples=stage/"grants/examples"
examples.mkdir(exist_ok=True)
shutil.copy("oracle/adapter/typed.inc",examples/"typed.rs")
