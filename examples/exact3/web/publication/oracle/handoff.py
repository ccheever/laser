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
    ref+='mod embed_build {\npub(crate) use super::bundle_module;\n'+fragment[:fragment.index('\n}')+2]+'\n}\n'
    adapter=Path('oracle/adapter/embed.rs').read_text()
    ref+=adapter[adapter.index('pub(crate) fn render'):adapter.index('pub fn build_embed')]
    body=Path('oracle/handoff.rs').read_text().replace('/* stock page */',stock)
    generated=work/'handoff.rs'
    generated.write_text(ref+body.replace('1_000_000',f'{limit:_}'))
    env=dict(os.environ,BINDINGS=str(work/'publication.rs'),PRIVATE_HISTORY=str(work/'history.rs'),
             PRIVATE_BUNDLE=str(work/'bundle.rs'),HAPTIC_JS=str(src/'press-haptic.js'))
    exe=generated.with_suffix('')
    subprocess.run(['rustc','--edition=2021','-O','-Awarnings',generated,'@'+str(work/'rust.args'),
                    '-L',work,'-lstatic=publication','-o',exe],env=env,check=True)
    count=int(subprocess.check_output([exe],text=True))
    assert count==limit
    return count

if __name__=='__main__':
    print(run(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])/'web/src',256))
