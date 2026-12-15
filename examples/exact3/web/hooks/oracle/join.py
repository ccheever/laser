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
    shutil.copy(web/'types.lsrk',tmp)
    closure='a_boundary flags facts reader writer fragments bootstrap ordinary rows text_writer'
    bodies=[(web/'controls'/(name+'.lsrk')).read_text() for name in closure.split()]
    bodies.extend(Path(name).read_text() for name in Path('order').read_text().splitlines())
    return 'from "text.lsrk" import base_validate\n'+'\n'.join(
        line for body in bodies for line in body.splitlines() if not line.startswith('from '))+'\n'
