"""Exercise both directions of native module calls on the frozen layouts."""
from test_report import checked
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp
from tempfile import TemporaryDirectory

def probe(dest):
    source = Path('shared.lsrk').read_bytes()
    digest = hashlib.sha256(source).hexdigest()
    assert digest == '39321ca65f332809e260b9490e25610f7914e8adb316e49e75c6449ccec360c5'
    (dest/'shared.lsrk').write_bytes(source)
    rows = {}
    for line in source.decode().splitlines():
        if line.startswith('pub record '):
            name = line.split()[2].rstrip(':')
            rows[name] = []
        elif line.startswith('\t'):
            field, width = re.fullmatch(r'\t(\w+): u(8|32|64)', line).groups()
            rows[name].append((field, (1 << int(width))-1-len(rows[name])))
    assert len(rows) == 42
    header = 'from "shared.lsrk" import '+', '.join(rows)+'\n'
    provider, main, functions = [header], [], []
    for i, (name, fields) in enumerate(rows.items()):
        make, take = f'dt_make_{i}', f'dt_take_{i}'
        functions.extend([make, take])
        args = ', '.join(f'{key}: {value}' for key,value in fields)
        checks = ''.join(f'\tif row.{key}!={value}: return {n+1}\n' for n,(key,value) in enumerate(fields))
        provider.append(f'pub fn {make}() -> {name}:\n\treturn {name}({args})\n')
        provider.append(f'pub fn {take}(row: {name}) -> u32:\n{checks}\treturn 0\n')
        main.append(f'pub fn test_dt_import_{i}() -> u32:\n\tlet row={make}()\n{checks}\treturn {take}(row: {name}({args}))\n')
    (dest/'provider.lsrk').write_text('\n'.join(provider))
    unit = dest/'imports.lsrk'
    unit.write_text(header + 'from "provider.lsrk" import '+', '.join(functions)+'\n\n'+'\n'.join(main))
    laser = os.environ['LASER']
    native = json.loads(sp.check_output([laser,'test',unit,'--json']))
    checked(native,unit)
    assert native['ok'] and native['passed']==len(rows) and len(native['arms'])==3, native
    wasm = dest/'imports.wasm'
    sp.check_output([laser,'build',unit,'--target=wasm32','--release','--lean','-o',wasm,'--json'])
    count = int(sp.check_output(['node','oracle/wasm.js',wasm]))
    assert count == len(rows)
    return dict(records=len(rows),fields=sum(map(len,rows.values())),sha256=digest,
                arms=native['arms'],tests=native['passed'],wasm=count)

if __name__ == '__main__':
    with TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        print(probe(Path(tmp)))
