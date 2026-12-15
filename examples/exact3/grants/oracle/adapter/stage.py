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
    start=s.index(signature)
    indent=s[s.rfind('\n',0,start)+1:start]
    b=s.index('\n'+indent+'}',a)
    s=s[:a+1]+'\n'+indent+'    '+call+s[b:]
# Store the already ordered K result without a second Rust ordering pass.
s=s.replace('grants: BTreeSet<Grant>,','grants: Vec<Grant>,').replace(
    '#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]\npub struct GrantSet',
    '#[derive(Clone, Default, PartialEq, Eq, Hash)]\npub struct GrantSet')
forward('pub fn none()', 'Self { grants:Vec::new() }')
forward('pub fn with(mut self,', 'views::insert(&mut self, grant); self')
forward('pub fn new(scheme:', 'Self { scheme:views::lower(scheme),host:views::lower(host),port }')
forward('pub fn parse(token:', 'ffi::gr_method(token.as_bytes()).unwrap().checked_sub(1).map(|n|Self::ALL[n as usize])')
forward('pub fn as_str(', 'views::method(self)')
forward('pub fn admits_origin(', 'subsumes::fetch_target_subsumes(self,&FetchTarget::Origin(origin.clone()))')
forward('fn admits(&self,', 'views::permits(&GrantSet::none().with(self.clone()),operation)')
forward('pub fn family_name(', 'views::family(self)')
forward('pub fn capability_specifiers(', 'self.iter().map(|g|views::row(g,1)).collect()')
forward('pub fn namespace_refusal(', 'views::namespace(capability,prefix)')
forward('pub(crate) fn is_scheme_source(', 'ffi::gr_scheme_source(target.as_bytes()).unwrap()')
forward('pub fn origin_of(', 'views::origin(url)')
forward('pub fn valid_name(', 'ffi::gr_valid_name(name.as_bytes()).unwrap()')
forward('pub fn new(path:', 'views::prefix(path)')
forward('pub fn covers(', 'views::prefix(path).is_some_and(|p|ffi::gr_covers(views::raw(self).as_bytes(),views::raw(&p).as_bytes()).unwrap())')
forward('fn fmt(&self,', 'f.write_str(&views::display(self))')
forward('pub fn map_fs(', 'views::map(self, resolve)')
forward('pub fn permits(', 'views::permits(self, operation)')
forward('pub fn parse(spec:', 'views::parse(spec)')
for name,tag in [('readable_env',5),('kept_secrets',7),('kv_scopes',8)]:
    forward('pub fn '+name+'(',f'views::projection(self, {tag})')
# Both grant grammars and origin_of now enter K. Drop the dead Rust URL
# implementation, including the wasm import, from the staged workspace.
s=s[:s.index('/// The suffix origin of')] + s[s.index('/// Secret and storage scope names'):]
s+='\nmod views {\n'+Path("oracle/adapter/views.inc").read_text()+'\n}\n'
s+='\n#[cfg(test)]\ninclude!(concat!(env!("GR_WORK"),"/probe-bindings.rs"));\n#[cfg(not(test))]\ninclude!(concat!(env!("GR_WORK"),"/native/grants.rs"));\n'
s+=Path("oracle/adapter/internal.inc").read_text()
(src/"lib.rs").write_text(s)
shutil.copy(Path('oracle/adapter/Cargo.lock') if Path('oracle/adapter/Cargo.lock').exists() else root/'Cargo.lock',stage/'Cargo.lock')

examples=stage/"grants/examples"
examples.mkdir(exist_ok=True)
shutil.copy("oracle/adapter/typed.inc",examples/"typed.rs")

# Retain public data layout, constants and the original out-of-line tests.
# None of the policy engine's original functions go in the integration build.
import re
policy = src / 'policy.rs'
text = policy.read_text()
decls = re.findall(r'(?ms)^#\[derive\([^\n]+\)\]\npub struct \w+ \{.*?^\}', text)
assert len(decls) == 10
header = text[text.index('#[path = "policy_parse.rs"]'):text.index('/// An OS/runner')]
policy.write_text(header + '\n'.join(decls) + '\n' + Path('oracle/adapter/engine.inc').read_text())
oracle_examples = stage.parent / "oracle/examples"
oracle_examples.mkdir(exist_ok=True)
for directory in [examples, oracle_examples]:
    shutil.copy("oracle/adapter/public.inc",directory/"public.rs")
    shutil.copy("oracle/adapter/grammar.inc",directory/"grammar.rs")
for directory in [stage/"grants/tests",stage.parent/"oracle/tests"]:
    directory.mkdir(exist_ok=True)
    shutil.copy("oracle/adapter/boundaries.inc",directory/"boundaries.rs")

from ownership import instrument
instrument()
