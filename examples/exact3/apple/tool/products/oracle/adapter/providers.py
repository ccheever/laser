"""Select intact sibling declarations in the lead's order for the linked build."""
from pathlib import Path
import sys, re

def source(products):
    sys.path.insert(0,str(Path('../oracle').resolve()))
    from projections import selected
    pieces=[]
    world=Path('../world')
    for name in (world/'order').read_text().splitlines():
        if name.endswith('/text.lsrk'):
            assert (world/name).read_bytes()==Path('vendor/base/007/text.lsrk').read_bytes()
            pieces.append((world/name).read_text())
        else:
            pieces.append(re.sub('^from .*import .*','',(world/name).read_text(),flags=re.M))
        if name=='target.lsrk': break
    canvas=Path('../canvas')
    for name,names in [('vendor/num/writer.lsrk','num_bytes'),('vendor/num/text.lsrk','num_ascii num_unsigned'),
                       ('vendor/canvas/utf8.lsrk','canvas_utf8'),('header.lsrk','at_canvas_size')]:
        pieces.append(selected((canvas/name).read_text(),names))
    pieces.append((canvas/'plan.lsrk').read_text())
    base=Path('vendor/base/007/text.lsrk').read_text()
    assert products.startswith(base)
    pieces.append(products[len(base):])
    return '\n'.join(pieces)

def install(lib):
    # Reuse the suppliers' loan adapters in the private overlay.
    world=Path('../world/oracle/adapter')
    bridge=(world/'bridge.rs').read_text()
    bridge=bridge[bridge.index('pub fn frame'):bridge.index('pub fn display')]
    adapter=(world/'world.rs').read_text()
    adapter=adapter[adapter.index('pub(super) fn contact_surfaces'):adapter.index('pub(super) fn attach')]
    plan=Path('../canvas/oracle/adapter/plan.rs').read_text().replace('crate::ffi::','k::').replace('-> Result<(), String>', '-> std::result::Result<(), String>')
    (lib/'src/build/product_inputs.rs').write_text(Path('oracle/adapter/inputs.rs').read_text()+
        '\nmod k { use super::Result; pub use super::products::k::*;\n'+bridge+'\n}\n'+adapter+plan)
