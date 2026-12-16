"""Keep the source snapshot byte-identical and isolate compiler-specific K."""
from pathlib import Path
import os

def number(src):
    if not os.environ['K_PIN'].startswith('91ed8193'): return src
    a=src.index('fn base_scale10(')
    b=src.index('fn base_shift(',a)
    assert 'let rem=exponent%9' in src[a:b]
    return src[:a]+Path('compat/scale.lsrk').read_text()+src[b:]

def stage(work):
    peers(work)
    path=work/'number.lsrk'
    body=path.read_text()
    updated=number(body)
    if updated!=body:
        path.write_text(updated)
        return 'compat/scale.lsrk'
    return 'original'

def peers(work):
    # The active group joins its private plan reader and walk in one unit.
    # Its contains predicate also needs web_active_index from auth.
    root=Path('../active')
    paths=[root/'vendor/plan'/name for name in
        ('types.lsrk','entry.lsrk','reader.lsrk','code/layout.lsrk','code/decode.lsrk')]
    auth=(root/'auth.lsrk').read_text()
    index=auth[auth.index('fn web_active_index('):auth.index('@export_abi',auth.index('fn web_active_index('))]
    # The plan reader's no_alloc proof needs base_validate in the unit.
    # Keep this instance private so viewport still owns the ABI symbols.
    base=(work/'text.lsrk').read_text().replace('@export_abi\n','').replace('pub fn base_', 'fn base_')
    parts=[base,*(p.read_text() for p in paths),'pub '+index,(root/'walk.lsrk').read_text()]
    (work/'walk.lsrk').write_text('\n'.join(parts))
    (work/'plan_view.lsrk').write_bytes(Path('../shared/plan_view.lsrk').read_bytes())
    selection=Path('oracle/vendor/web/windows/selection.lsrk').read_text()
    (work/'policy.lsrk').write_text(selection[selection.index('// Ancestry is nearest first.'):].replace('@export_abi\n',''))
    (work/'versions.lsrk').write_text(base+'\n'+Path('../bindings/versions.lsrk').read_text())
