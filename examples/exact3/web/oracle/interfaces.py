"""Check the frozen descriptors through real sibling imports, without Rust."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

root = Path(os.environ['TMPDIR'])/'interfaces'
root.mkdir(exist_ok=True)
types = Path('types.lsrk')
shutil.copyfile(types, root/types.name)
records = re.findall(r'(?m)^pub record (Web\w+):\n((?:\t\w+: [iu]\d+\n)+)', types.read_text())
assert len(records) == types.read_text().count('pub record ')
names = ', '.join(name for name, _ in records)
decl = 'from "types.lsrk" import '+names
calls = ['web_copy_'+name for name, _ in records]
provider = [decl]
consumer = [decl, 'from "copies.lsrk" import '+', '.join(calls)]
fields = 0
for (name, body), fn in zip(records, calls):
    provider.append(f'pub fn {fn}(item: {name}) -> {name}:\n\treturn item')
    values = {}
    for i, line in enumerate(body.splitlines()):
        field, kind = line.strip().split(': ')
        values[field] = (1 << (int(kind[1:])-2))+i
        fields += 1
    args = ', '.join(f'{key}: {value}' for key, value in values.items())
    consumer.append(f'pub fn test_web_{name}() -> bool:\n\tlet item={fn}(item: {name}({args}))')
    for key, value in values.items():
        consumer.append(f'\tif item.{key}!={value}: return false')
    consumer.append('\treturn true')
(root/'copies.lsrk').write_text('\n'.join(provider)+'\n')
(root/'imports.lsrk').write_text('\n'.join(consumer)+'\n')
laser = os.environ['LASER']
run = subprocess.check_output
result = json.loads(run([laser, 'test', 'imports.lsrk', '--json'], cwd=root))
assert result['ok'] and result['passed'] == len(records)
print(result, flush=True)
wasm = ['build', 'imports.lsrk', '--lean', '--release', '--target=wasm32', '-o', 'imports.wasm']
print(run([laser, *wasm], cwd=root, text=True))
script = """
const fs = require('node:fs')
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('imports.wasm'))).exports
const ptr = Number(k.__heap_base.value)
if (ptr + 4 > k.memory.buffer.byteLength) k.memory.grow(1)
let n = 0
for (const name of Object.keys(k).filter(key => key.startsWith('laser_test_web_Web'))) {
    const ram = Buffer.from(k.memory.buffer)
    ram[ptr] = 0
    if (k[name](ptr) || ram[ptr] !== 1) throw Error(name)
    n++
}
console.log(n)
"""
count = int(run(['node', '-e', script], cwd=root))
assert count == len(records)
report = dict(compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
              records=len(records), fields=fields, passed=result['passed'], arms=result['arms'],
              wasm_calls=count, commands=['$LASER test imports.lsrk --json', '$LASER '+' '.join(wasm),
                                         'node -e (run all exported descriptor checks)'])
print(report)
Path('interfaces.json').write_text(json.dumps(report, indent=2)+'\n')
