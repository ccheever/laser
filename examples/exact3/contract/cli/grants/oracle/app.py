"""Install the two versions of grants in a standalone comparison crate."""
import os
from pathlib import Path
import shutil
import re

here=Path(__file__).parent
src=Path(os.environ['RUST_TREE'])/'contract/cli'
ref=(src/'src/grants.rs').read_text()
Path('reference.rs').write_text((src/'src/grants/literals.rs').read_text())
Path('original').mkdir(exist_ok=True)
shutil.copyfile(src/'src/grants/literals.rs','original/literals.rs')
Path('original.rs').write_text(ref)
Path('ported').mkdir(exist_ok=True)
impl=(here/'adapter/grants.rs').read_text()
for name,ans in [('kept_names','vec![]'),('check','vec![]'),('source_use','None')]:
    pattern=rf'(pub(?:\(crate\))? fn {name}\(.*?\).*?\{{)'
    impl,n=re.subn(pattern,r'\1\n    if crate::skip("'+name+'") {return '+ans+'}',impl)
    assert n==1
# Faults at the K call itself, independent of the function-entry controls.
append = 'fn append(&mut self, path: &Path) {'
commit = 'assert!(id >= 0, "source paths exceed a K loan");'
order = 'io.order.resize(io.cursor[1] as usize, 0);'
sorted_ids = 'assert_eq!(n as usize, io.cursor[1] as usize);'
assert all(impl.count(site) == 1 for site in (append, commit, order, sorted_ids))
impl = impl.replace(append, append + ' if crate::skip("skip_path") { return; }')
impl = impl.replace(commit, commit + ' if crate::skip("replace_path") { self.cursor = [0, 0]; }')
impl = impl.replace(order, 'if !crate::skip("skip_order") { ' + order)
impl = impl.replace(sorted_ids, sorted_ids + ' if crate::skip("replace_order") { io.order.reverse(); } }')
collect = "let status = cli_k::cli_grant_collect("
published = "self.lits.truncate(cursor[1] as usize);"
assert impl.count(collect) == impl.count(published) == 1
impl = impl.replace(collect, 'if crate::skip("skip_collect") { return None; } ' + collect)
impl = impl.replace(published, published + ' if crate::skip("replace_collect") { self.lits.clear(); }')
assert impl.count("let n = cli_k::cli_grant_publish(")==1
impl=impl.replace("let n = cli_k::cli_grant_publish(",
                  'if crate::skip("skip_publication") {break 0;} let n = cli_k::cli_grant_publish(')
assert impl.count("if n == -5 {")==1
impl=impl.replace("if n == -5 {", 'if crate::skip("replace_publication") && n > 0 {rows[1]^=1;} if n == -5 {')
walk='let length = cli_k::cli_grant_walk(roots, &ends, &mut order).unwrap();'
assert impl.count(walk)==1
impl=impl.replace(walk, 'let length = if crate::skip("skip_walk") {0} else {cli_k::cli_grant_walk(roots, &ends, &mut order).unwrap()}; if crate::skip("replace_walk") {order.sort();}')
Path('ported.rs').write_text('use crate::cli_k;\n'+impl)
Path('ported/literals.rs').write_text('use crate::cli_k;\n'+(here/'adapter/literals.rs').read_text())
Path('app_link.rs').write_text((here/'adapter/link.rs').read_text()+(here/'adapter/reader_link.rs').read_text())
midi=(src/'tests/it/midi.rs').read_text()
test=midi[midi.index('fn reaching_midi_without_its_grant_warns_at_the_call()'):]
source=re.search(r'let src = (".*?");',test)[1]
Path('inputs.rs').write_text('const RESOURCE:&str='+source+';\n'+midi[midi.index('fn app('):midi.index('#[test]')])
shutil.copyfile(here/'app_cases.rs','app_cases.rs')
shutil.copyfile(here/'app_vectors.rs','app_vectors.rs')
with Path('original.rs').open('a') as f:
    f.write("""
pub(super) fn uses(file:&File)->Vec<(u32,Span,usize)> {
    let mut rows=vec![];
    if let Some((span,call))=first_use(file,&DEVICES[0]){
        rows.push((if call=="`exactMIDI()`" {1}else{2},span,0));
    }
    for (_,span,call) in module_uses(file){
        let module=file.modules.iter().position(|m|format!("`{}`",m.declared)==call).unwrap();
        rows.push((6,span,module*8));
    }
    rows
}
""")
with Path('ported.rs').open('a') as f:
    f.write("""
pub(super) fn capture(file:&File)->(Vec<u8>,[Vec<u32>;6],Vec<Span>) {
    let mut s=Syntax::new(file);
    let _=s.uses(file);
    (s.data.0,[s.resources,s.statements,s.shapes,s.fields,s.modules,s.lines],s.spans)
}
""")

# Retain the original branch expressions. Replace directory, stat and
# append effects with the corresponding one-entry responses.
skip=ref[ref.index('const SKIP:'):ref.index(';',ref.index('const SKIP:'))+1]
fragment=ref[ref.index('        let name = name.to_string_lossy();'):ref.index('\n    }\n}',ref.index('fn sources('))]
for original,reply in [('continue;', 'return 9;'), ('path.is_dir()', 'directory'),
                       ('sources(&path, depth + 1, out);', 'return 8;'), ('out.push(path);','return 11;')]:
    assert fragment.count(original)==1
    fragment=fragment.replace(original,reply)
Path('entries.rs').write_text(skip+"""
fn classify(name:&std::ffi::OsStr, depth:usize, directory:bool)->i32 {
"""+fragment+'\n    9\n}\n')
shutil.copyfile(here/'entries_cases.rs','entries_cases.rs')
shutil.copyfile(here/'account_cases.rs','account_cases.rs')

# Compare capacity arithmetic at the ABI limit without allocating huge loans.
with Path('ported.rs').open('a') as f:
    f.write("""
pub(super) fn capacity(items:usize, width:usize, prefix:usize)->usize {
    loan(items, width, prefix)
}
""")
