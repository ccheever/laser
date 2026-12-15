from pathlib import Path as P
import shutil

def stage(work, parent):
    for p in P('vendor/base').glob('*.lsrk'):
        assert p.read_bytes()==(parent/'../base/snapshot/006'/p.name).read_bytes()
        print(p.name,'006')
        shutil.copy(p,work)
    shutil.copy(parent/'types.lsrk',work)
    sanitizer=(parent/'sanitize/sanitize.lsrk').read_text()
    snippet=sanitizer[sanitizer.index('fn web_sanitize_append'):sanitizer.index('// Preserve malformed input')]
    src='from "ascii.lsrk" import base_ascii_eq\n'+'\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk')))
    src+='\n'+snippet
    (work/'output.lsrk').write_text(src)
    return src
