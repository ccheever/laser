"""Install the guard and two pointer bindings in a private Cargo tree."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys

here=Path(__file__).resolve().parent
rust=Path(os.environ['RUST_TREE'])
work=Path.cwd()
tree=work/'overlay'
src=tree/'plan/src/collection'
if not tree.exists():
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
for name in (src,src.with_suffix('.rs'),src/'body.rs',src/'write_sites.rs'):
    assert not name.is_symlink() and name.resolve().is_relative_to(tree)
s=(rust/'plan/src/collection.rs').read_text()
s=s.replace('use body::Body;','')
for old,new in [
    ('Body::read(&body)?.check::<true, true>(first,','body::check::<true, true>(&body, first,'),
    ('Body::read(body)?.check::<EXTENDED, PROJECTED>(&declaration,',
     'body::check::<EXTENDED, PROJECTED>(body, &declaration,')]:
    assert s.count(old)==1
    s=s.replace(old,new)
replacement=(here/'functions.rs').read_text()
for name in ['served_graphql_pointer','parse_field_pointer']:
    start='pub fn '+name+'('
    a=s.index(start)
    b=s.index('\n}',a)+2
    i=replacement.index(start)
    j=replacement.index('\n}',i)+2
    s=s[:a]+replacement[i:j]+s[b:]
src.with_suffix('.rs').write_text(s)
shutil.copyfile(here/'body.rs',src/'body.rs')
# A projected input loan is invisible until the K check really visits
# sites. Retain the feature's atomic transport for the Rust observer.
raw=(rust/'plan/src/collection/write_sites.rs').read_text()
(src/'write_sites.rs').write_text(raw+'''
impl WriteSites {
    pub(super) fn k_loan(&self) -> &[WriteSite] { &self.rows }
    pub(super) fn k_charge(&self, n:usize) { self.work.visits.fetch_add(n,Relaxed); }
}
''')
binding=work/'linkedabi/linked.rs'
if sys.argv[1:]==['negative']:
    s=binding.read_text()
    for name,value in [('plan_guard_check','false'),('plan_guard_pointer','u32::MAX'),
                       ('plan_collection_served_graphql_pointer','false')]:
        start=s.index('pub fn '+name+'(')
        at=s.index('{',start)+1
        skip='\n    if std::env::var("PLAN_SKIP").as_deref()==Ok("'+name+'") { eprintln!("omitted '+name+'"); return Ok('+value+'); }'
        s=s[:at]+skip+s[at:]
    binding=work/'negative.rs'
    binding.write_text(s)
lib='libplan_collection_k'+('-negative' if sys.argv[1:] else '')+'.rlib'
subprocess.run([os.environ['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_collection_k',
                '--edition=2021','-O',binding,'-Lnative=.','-lstatic=linked','-o',lib],check=True)
