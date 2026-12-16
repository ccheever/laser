"""Preserve private upstream types. Stage flat imports as siblings."""
from pathlib import Path
import shutil

def assemble(dest, units):
    dest = Path(dest)
    header = []
    bodies = []
    def use(module, names, source):
        shutil.copyfile(source, dest/module)
        header.append(f'from "{module}" import {names}')
    shared = []
    base = []
    if 'state_path' in units:
        bodies.append(Path('vendor/plan/types.lsrk'))
        shared.append('DtRoot')
        base.append('base_validate')
    if 'census' in units:
        shared.append('DtFinding')
        base.extend(['base_validate','base_find','base_compare','base_scalar','base_whitespace'])
    if 'mirror' in units:
        bodies.append(Path('vendor/engine/core/shared/style.lsrk'))
        bodies.append(Path('vendor/engine/core/shared/journal.lsrk'))
        bodies.append(Path('vendor/engine/core/types.lsrk'))
        shared.append('DtCursor')
        base.append('base_validate')
    if 'state_path' in units or 'mirror' in units:
        use('radix.lsrk', ', '.join(n for u,n in [('state_path','base_nibble'),('mirror','base_padded')] if u in units), 'vendor/base/radix.lsrk')
    if shared:
        use('shared.lsrk', ', '.join(dict.fromkeys(shared)), 'shared.lsrk')
    if base:
        use('text.lsrk', ', '.join(dict.fromkeys(base)), 'vendor/base/text.lsrk')
    bodies.extend(Path('lead',u+'.lsrk') for u in units)
    return '\n'.join(header + [p.read_text() for p in bodies])
