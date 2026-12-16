from pathlib import Path as P
import shutil

def stage(work, parent):
    for p in P('vendor/base').glob('*.lsrk'):
        assert p.read_bytes()==(parent/'../base/snapshot/007'/p.name).read_bytes()
        print(p.name,'007')
        shutil.copy(p,work)
    shutil.copy(parent/'types.lsrk',work)
    # Bind the lead's actual side module in scratch without a group copy.
    target=(parent/'shared/file_map.lsrk').resolve(strict=True)
    link=work/'file_map.lsrk'
    import os
    link.unlink(missing_ok=True)
    os.link(target,link)
    sanitizer=(parent/'sanitize/sanitize.lsrk').read_text()
    snippet=sanitizer[sanitizer.index('fn web_sanitize_append'):sanitizer.index('// Preserve malformed input')]
    src='from "ascii.lsrk" import base_ascii_eq\n'+'\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk')))
    lines=src.splitlines()
    src='\n'.join([x for x in lines if x.startswith('from ')]+[x for x in lines if not x.startswith('from ')])
    src+='\n'+snippet
    (work/'output.lsrk').write_text(src)
    return src
