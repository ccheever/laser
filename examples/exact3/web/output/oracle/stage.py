from pathlib import Path as P
import shutil

def stage(work, parent):
    # R13: each vendored base file must equal the newest published snapshot.
    snapshots=sorted(d for d in (parent/'../base/snapshot').iterdir() if d.is_dir())
    newest=snapshots[-1]
    for p in sorted(P('vendor/base').glob('*.lsrk')):
        equal=[d.name for d in snapshots if (d/p.name).is_file() and (d/p.name).read_bytes()==p.read_bytes()]
        assert newest.name in equal,(p.name,'equals',equal,'newest',newest.name)
        print(p.name,newest.name)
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
