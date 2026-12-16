"""Construct a test overlay in scratch from declarations and intact test bodies."""
import os,pathlib,re
d=pathlib.Path(os.environ['OVERLAY'])/'markdown'
r=pathlib.Path(os.environ['R'])/'markdown/src'
out=pathlib.Path('oracle/adapter/forward.rs').read_text()
out+='\n'+pathlib.Path('oracle/adapter/limits.rs').read_text()+'\n'
out+='\n'+pathlib.Path('oracle/adapter/carry.rs').read_text()+'\n'
# The provider API lends a static str. Only the strings in K's vocabulary
# need static storage. The K call still selects and emits the actual name.
providers=pathlib.Path('segment.lsrk').read_text().split('fn md_provider(')[1]
names=re.findall(r'md_field\(s: b"([a-z]+)"',providers)
if not names:raise ValueError('missing provider literals')
out=out.replace('/*provider literals*/',','.join('"'+v+'"' for v in names))
wide=pathlib.Path('oracle/adapter/wide.rs').read_text()
for n in [8,128]:
    wide=wide.replace(f'/*{n} banks*/',','.join(['next()']*n))
out+='\n'+wide+'\n'
for module in ['lib','atoms','segment','style','edit','pieces','reply','selection']:
    s=(r/(module+'.rs')).read_text()
    for decl in re.findall(r'^#\[derive[^\n]+\n(?:#\[[^\n]+\n)*pub (?:struct|enum) .*?^\}',s,re.M|re.S):
        out+='\n'+decl+'\n'
    if module=='lib':
        out+='\n'.join(re.findall('^pub const .*',s,re.M))+'\n'
    if module in ('reply','segment'):
        out+='\n#[cfg(test)]\nmod '+module+'_unit {\n'+s.split('mod tests {')[1]
    if module=='style':
        out+='\n'+s[s.index('#[test]'):]
out+='\n#[cfg(test)] mod atoms_tests;\n'
(d/'src/lib.rs').write_text(out)
(d/'build.rs').write_text('''
fn main() {
    let d=std::env::var("D").unwrap();
    println!("cargo:rustc-link-search=native={d}/k");
    println!("cargo:rustc-link-lib=static=md");
    println!("cargo:rerun-if-changed={d}/k/libmd.a");
}
''')
