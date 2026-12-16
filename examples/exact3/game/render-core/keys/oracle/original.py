"""Use the pinned private Rust diagnostic bodies as vector oracles."""
from pathlib import Path

def prepare(work, source):
    bodies = []
    for unit, name in [('keys', 'undeclared'), ('keyed', 'unrecorded')]:
        text = (source/(unit+'.rs')).read_text()
        start = text.index('pub(crate) fn '+name+'(')
        bodies.append(text[start:text.index('\n}',start)+2])
    (work/'diagnostics.rs').write_text('\n'.join(bodies)+'\n')
    (work/'shader_adapter.rs').write_bytes((Path(__file__).parent/'adapter/shader.rs').read_bytes())
