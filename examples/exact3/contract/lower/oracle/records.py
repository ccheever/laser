"""Generate native consumers of every field and constructor in the frozen file."""
from pathlib import Path
import re, shutil

def probe(src, work):
    shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
    types = (work/'types.lsrk').read_text()
    records = re.findall(r'^pub record (\w+):\n((?:  \w+: \w+\n)+)', types, re.M)
    assert len(records) == types.count('pub record ')
    imports = []
    calls = []
    count = 0
    for name, body in records:
        imports.append(f'from "types.lsrk" import {name}')
        fields = re.findall(r'  (\w+): (\w+)',body)
        args = ', '.join(f'{key}: {i+1}' for i,(key,_) in enumerate(fields))
        calls.extend([f'pub fn test_cl_import_{name}() -> bool:', '  facets no_gc',
                      f'  let row={name}({args})'])
        for i,(key,_) in enumerate(fields):
            calls.append(f'  if row.{key}!={i+1}: return false')
        calls.extend(['  return true',''])
        count += len(fields)
    (work/'records.lsrk').write_text('\n'.join(imports+['']+calls))
    return len(records),count
