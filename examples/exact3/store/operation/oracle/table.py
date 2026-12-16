"""Check the generator against Rust's build output and reject bad layouts."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
sys.dont_write_bytecode = True
from results import allocation_refused, completed

s = Path(os.environ['S'])
laser = os.environ['LASER']
raw = (Path(os.environ['R']) / 'tables/operation.json').read_bytes()
rust = (s/'operation.rs').read_text()
constants = dict(re.findall(r'pub const (\w+): \w+ = (\d+);', rust))
assert len(constants) == 10
enums, instructions = rust.split("pub enum Instruction")
for section, prefix in [(enums, ''), (instructions, 'TAG_')]:
    for tag, name in re.findall(r'(\d+) => Self::(\w+)', section):
        constants[prefix + name.upper()] = tag
assert len(constants) == 32, constants
generated = dict(re.findall(r'const OP_(\w+): u\d+=(\d+)', (s/'constants.lsrk').read_text()))
for key, value in constants.items():
    assert generated[key] == value, key


def literal(b):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in b) + '"'


# Digest and tags are checked independently above. Compare both generated
# files across backends and check nonpublication on schema rejection.
src = """
fn op_same_bytes(a, b: Slice[u8], n: u32) -> bool:
    facets no_gc, fuel
    if n!=b.len: return false
    for i in 0..<n:
        if a[i]!=b[i]: return false
    return true

fn op_table_case(data: Slice[u8], wanted: bool) -> bool:
    facets no_gc, fuel
    var dst: FixedArray[u8,40000]=fixed_new()
    var abi: FixedArray[u8,40000]=fixed_new()
    var lens: FixedArray[u32,2]=fixed_new()
    let ok=op_schema(data:, edit dst: dst.as_mut_slice(), edit abi: abi.as_mut_slice(), edit lengths: lens.as_mut_slice())
    if ok!=wanted: return false
    if not ok: return lens[0]==0 and lens[1]==0
""" + f"""
    if not op_same_bytes(a: dst.as_slice(), b: {literal((s/'constants.lsrk').read_bytes())}, n: lens[0]): return false
    return op_same_bytes(a: abi.as_slice(), b: {literal((s/'types.rs').read_bytes())}, n: lens[1])
"""
cases = [raw]
for before, after in [(b'"magic"', b'"mag ic"'), (b'"Type":', b'"":'),
                      (b'"Text": 1', b'"1ext": 1'), (b'"Bool": 3', b'"Bool": 256'),
                      (b'key_arity', b'key_aritx'), (b'["i64"]', b'["i65"]'),
                      (b'"tag": 12', b'"tag": 11'), (b'"tag": 1,', b'"tag": 256,'),
                      (b'"Bool": 3', b'"Bool": 2'), (b'tags": []', b'tags": [0]'),
                      (b'tags": []', b'tags": [99,99]'), (b'0-or-1', b'anything'),
                      (b'["arity", "u8"]', b'["arity", "u8foo"]'),
                      (b'"digest", "u64"', b'"digest", "u32"')]:
    assert before in raw
    cases.append(raw.replace(before, after, 1))
# Each layout bound is checked against the fixed K storage before emission.
for name, limit in json.loads(raw)['limits'].items():
    token = f'"{name}": {limit}'.encode()
    assert raw.count(token) == 1
    cases.append(raw.replace(token, f'"{name}": {limit+1}'.encode()))
for i, data in enumerate(cases):
    src += f"""
pub fn test_op_table_{i}() -> bool:
    facets no_gc, fuel
    return op_table_case(data: {literal(data)}, wanted: {str(i == 0).lower()})
"""
src = (s/'table.lsrk').read_text() + src.replace('    ', '\t')
vectors = src[src.index('fn op_same_bytes'):]
assert vectors == Path('oracle/schema-vectors.lsrk').read_text()
src += Path('oracle/schema-guards.lsrk').read_text()
path = s / 'schema_tests.lsrk'
path.write_text(src)
answer = subprocess.check_output([laser, 'test', str(path), '--json'])
(s/'schema.json').write_bytes(answer)
assert completed(json.loads(answer), path)['passed'] == len(cases)+1
path.write_text(src.replace('if tags[retired]!=0:', 'if tags[retired]==0:'))
mutant = subprocess.run([laser, 'test', str(path), '--json'], capture_output=True)
(s/'schema_mutation.json').write_bytes(mutant.stdout)
assert mutant.returncode == 1 and completed(json.loads(mutant.stdout), path)['failed'] > 0

# Reproduce the unchecked-layout defect independently of tag collisions.
path.write_text(src.replace('if v!=op_capacity(name:): return false', 'if v>65535: return false'))
unsafe = subprocess.run([laser, 'test', str(path), '--json'], capture_output=True)
(s/'capacity_mutation.json').write_bytes(unsafe.stdout)
assert unsafe.returncode == 1 and completed(json.loads(unsafe.stdout), path)['failed'] == 10

# The counting allocator in Rust cannot observe allocations by native K.
# Inject one into the decoder path and require the allocation gate to stop it.
path = s / 'alloc.lsrk'
op = (s/'op.lsrk').read_text()
pos = op.index('\n', op.index('certify no_alloc', op.index('pub fn op_finish(')))
path.write_text(op[:pos] + '\n\tvar heap: Arena[u32]=arena_new(1)\n\tif not heap.fill(1,0): return 19' + op[pos:])
bad = subprocess.run([laser, 'build', str(path), '--release', '--lean', '--target=native64',
                      '--emit-abi', str(s/'badalloc')], capture_output=True)
(s/'alloc.log').write_bytes(bad.stdout + bad.stderr)
assert bad.returncode and allocation_refused((bad.stdout + bad.stderr).decode())
