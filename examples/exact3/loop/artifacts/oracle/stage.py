"""Match the joined process imports without compiling unrelated services."""
from pathlib import Path
import shutil

def stage_process(folder):
    for f in Path('vendor/shared').glob('*.lsrk'):
        shutil.copyfile(f,folder/f.name)
    src=Path('vendor/process')
    body=(src/'effects.lsrk').read_text()
    put=body[body.index('fn lo_process_put('):body.index('fn lo_process_dec(')]
    shell=(src/'commands.lsrk').read_text().split('@export_abi')[1]
    base=Path('vendor/base')
    parts=['from "text.lsrk" import base_find, base_validate, base_scalar, base_encode_scalar',
           'from "number.lsrk" import base_display','from "fields.lsrk" import BaseJsonStep']
    for name in ['radix','pull','json']:
        lines=(base/(name+'.lsrk')).read_text().splitlines()
        parts.extend(l for l in lines if not l.startswith('from "'))
    (folder/'process.lsrk').write_text('\n'.join(parts)+'\n'+put+'@export_abi'+shell)
