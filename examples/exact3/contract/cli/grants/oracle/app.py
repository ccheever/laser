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
