"""Exercise every shared field through a real, unchanged native import."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys


def probe(root, work, rust):
    dst = work/'imports'
    dst.mkdir()
    schema = root/'types.lsrk'
    shutil.copyfile(schema, dst/schema.name)
    text = schema.read_text()
    records = dict(re.findall(r'^pub record (\w+):\n((?:\t[^\n]+\n?)+)', text, re.M))
    assert len(records) == text.count('pub record ') > 0
    lines = ['from "types.lsrk" import ' + ', '.join(records)]
    fields = {}
    for i, (name, body) in enumerate(records.items()):
        names = [s.split(':')[0].strip() for s in body.splitlines()]
        fields[name] = len(names)
        # Build, copy across the ABI and read every field, including u8 and i32.
        values = ', '.join(f'{field}: {j+1}' for j, field in enumerate(names))
        args = ', '.join(f'{field}: row.{field}' for field in names)
        lines.extend(['', '@export_abi', f'pub fn rc_echo_{i}(row: {name}) -> {name}:',
                      '\tfacets no_gc', f'\treturn {name}({args})',
                      '', f'pub fn test_rc_schema_{i}() -> bool:', '\tfacets no_gc',
                      f'\tlet r=rc_echo_{i}({name}({values}))'])
        lines.extend(f'\tif r.{field}!={j+1}: return false' for j, field in enumerate(names))
        lines.append('\treturn true')
    (dst/'consumer.lsrk').write_text('\n'.join(lines)+'\n')
    laser = os.environ['LASER']
    def run(*args):
        p = subprocess.run([laser, *args], cwd=dst, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (dst/(args[0]+'.log')).write_text(p.stdout)
        if p.returncode:
            raise SystemExit(p.stdout[-2300:])
        return p.stdout
    run('build','consumer.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libconsumer.a')
    output = run('test','consumer.lsrk')
    assert f'{len(records)}/{len(records)} passed' in output, output[-1000:]
    from loans import exercise
    summary = dict(record_loans=exercise(text, work, rust), native_imports=len(records), fields=sum(fields.values()), layouts=fields,
                   release_lean=True, test_arms=3)
    (work/'imports.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(f'{len(records)} native imports, {sum(fields.values())} fields.',output.strip())


if __name__ == '__main__':
    probe(Path(__file__).resolve().parents[1], Path(sys.argv[1]), sys.argv[2:] == ['check'])
