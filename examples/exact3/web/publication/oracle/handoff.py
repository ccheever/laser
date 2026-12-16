"""Compare the mixed adapter to the source expressions with private helpers in scope."""
import os, subprocess
from pathlib import Path

def run(work,src,limit=1_000_000):
    # Reuse the generated private declarations, including the original
    # route hash, inline CSS escape, HTML escape and window-mode attribute.
    scale=(work/'scale.rs').read_text()
    pages=(work/'file_compare.rs').read_text()
    lib=(src/'lib.rs').read_text()
    stock=lib[lib.index('        if !viewport.is_empty() {\n            page.html.insert_str'):lib.index('        if !options.development && options.fragment.is_none() && snapshot.is_none() {')]
    script=(work/'script.rs').read_text()
    ref=script[script.index('mod sanitize'):script.index('\n}}')+3]+'\n'
    ref+=pages[pages.index('mod publication {'):pages.index('mod resource {')]
    ref+=pages[pages.index('mod output {'):pages.index('#[derive',pages.index('mod output {'))]
    ref=ref.replace('pub struct Page {','pub struct Page { pub press_haptic:bool,')
    ref+='use projection::Page;\n'+scale[scale.index('struct Plan {'):scale.index('mod output {')]
    fragment=script
    fragment=fragment[fragment.index('pub(crate) fn fragment_document('):]
    ref+='mod embed_build {\npub(crate) use super::{bundle_module,render};\n'+fragment[:fragment.index('\n}')+2]+'\n}\n'
    adapter=Path('oracle/adapter/embed.rs').read_text()
    ref+=adapter[adapter.index('pub(crate) fn render'):adapter.index('pub fn build_embed')]
    body=Path('oracle/handoff.rs').read_text().replace('/* stock page */',stock)
    entry=(src/'build_entry.rs').read_text()
    body=body.replace('/* original session */',entry[entry.index('#[derive(Default)]\npub struct DevSession'):entry.index('fn build_cached(')])
    body=body.replace('/* take */',entry[entry.index('census.asset_cache = Some(std::mem::take'):entry.index('    let compiled;')])
    body=body.replace('/* restore */',entry[entry.index('    if result.exit_code == 0 {'):entry.index('    result\n}')])
    for label,key in [('findings','warnings'),('layout','layout_warnings')]:
        start=entry.index('for warning in &prepared.'+key)
        indent=entry[entry.rindex('\n',0,start)+1:start]
        body=body.replace('/* stock '+label+' */',entry[start:entry.index('\n'+indent+'}',start)+len(indent)+2])
    skipped=(src/'app_data_types.rs').read_text().split('const SKIPPED: Id = Id {')[1].split('name: ')[1].split(',')[0]
    body=body.replace('/* skipped id */',skipped)
    for file in ('cache.rs','notes.rs'):
        body=body.replace('include!("adapter/'+file+'");', Path('oracle/adapter',file).read_text())
    embed=(src/'embed_build.rs').read_text()
    start=embed.index('pub fn build_recorded_embed(')
    body=body.replace('/* stock embed */',embed[start:embed.index('\n}',start)+2])
    body=body.replace('/* mixed embed */',adapter[adapter.index('pub fn build_recorded_embed('):])
    generated=work/'handoff.rs'
    generated.write_text(ref+body.replace('1_000_000',f'{limit:_}'))
    env=dict(os.environ,PRIVATE_TAG=str(work/'tag.rs'),BINDINGS=str(work/'publication.rs'),PRIVATE_HISTORY=str(work/'history.rs'),
             PRIVATE_BUNDLE=str(work/'bundle.rs'),HAPTIC_JS=str(src/'press-haptic.js'))
    exe=generated.with_suffix('')
    subprocess.run(['rustc','--edition=2021','-O','-Awarnings',generated,'@'+str(work/'rust.args'),
                    '-L',work,'-lstatic=publication','-o',exe],env=env,check=True)
    count=int(subprocess.check_output([exe],text=True))
    assert count==limit
    return count

if __name__=='__main__':
    print(run(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])/'web/src',256))
