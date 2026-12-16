from pathlib import Path
import os, shutil
from hashlib import sha256

# The lead resolves imports by declaration. Standalone checks need only
# the controls writer closure. Preserve the sibling implementation bodies.
def join(tmp):
    web = Path(os.environ.get('HOOK_WEB','..')).resolve()
    base = web.parent/'base/snapshot'
    latest = sorted(base.iterdir())[-1]
    for p in Path('vendor/base').glob('*/*.lsrk'):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name, 'matches base', latest.name, flush=True)
        shutil.copy(p,tmp)
    for p in Path('vendor/plan').rglob('*.lsrk'):
        assert p.read_bytes()==(web.parent/p.relative_to('vendor')).read_bytes(),p
    shutil.copy(web/'types.lsrk',tmp)
    closure='a_boundary flags facts reader writer fragments bootstrap ordinary rows text_writer'
    bodies=[(web/'controls'/(name+'.lsrk')).read_text() for name in closure.split()]
    bodies.extend((web/'events'/(name+'.lsrk')).read_text() for name in ['bytes','diagnostic'])
    bodies.append((web/'events/edits.lsrk').read_text().split('@export_abi\npub fn web_events_anchor')[0])
    bodies.extend(Path(name).read_text() for name in Path('order').read_text().splitlines())
    return 'from "types.lsrk" import WebSpan\n'+'\n'.join(
        line for body in bodies for line in body.splitlines() if not line.startswith('from '))+'\n'
