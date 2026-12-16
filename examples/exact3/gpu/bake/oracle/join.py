"""Keep the checked-in vendor modules byte-identical. Share numeric records by import."""
import os
from pathlib import Path
import shutil

def join():
    directory = Path(os.environ['S'])
    shutil.copyfile('owned/fields.lsrk', directory/'fields.lsrk')
    sources = [Path(part+'.lsrk') for part in Path('order').read_text().split()]
    sources.extend(p for p in sorted(Path('owned').glob('*.lsrk')) if p.name != 'fields.lsrk')
    # Owners must be declared before their first construction.
    stream = Path('owned/streaming.lsrk')
    sources.remove(stream)
    sources.insert(sources.index(Path('coordinate_one.lsrk')), stream)
    imports, lines = [], []
    for p in sources:
        for line in p.read_text().splitlines():
            # The independent manifest library supplies these external
            # symbols in Cargo. Keep bake's internal helpers private.
            if p.parts[0]=='vendor' and line=='@export_abi':
                continue
            if p.parts[0]=='vendor' and line.startswith('pub fn '):
                line=line[4:]
            if line.startswith('from "'):
                if line not in imports:
                    imports.append(line)
            else:
                lines.append(line)
        lines.append('')
    return '\n'.join(imports+['']+lines)

if __name__ == '__main__':
    print(join())
