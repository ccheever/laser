"""Run Cargo's actual build script on the pinned table and a second layout."""
import json
import os
from pathlib import Path
import subprocess
import sys
sys.dont_write_bytecode = True
from results import completed

s = Path(os.environ['S'])
r = Path(os.environ['R'])
out = s/'generator-oracle'
(out/'tables').mkdir(exist_ok=True, parents=True)
rows = [json.loads(line) for line in (s/'artifacts.jsonl').read_text().splitlines()]
build, = [row for row in rows if row.get('target', {}).get('kind') == ['custom-build']
          and Path(row['target']['src_path']).resolve() == (r/'build.rs').resolve()]
exe, = build['filenames']
raw = (r/'tables/operation.json').read_bytes()
other = json.loads(raw)
other['limits'] = dict(reversed(list(other['limits'].items())))
other['enums'] = {'Compare': {'Lt': 255, 'Lte': 11, 'LtA': 0, 'Long': 17, 'Lo': 12}, 'Type': {'Int': 3, 'Bool': 4}}
other['instructions'][0]['tag'] = 255
other['instructions'][0]['tuple'] = ['u64']
other['instructions'][1]['fields'].append(['flag', 'bool'])
other['instructions'][9]['name'] = 'Invert'
other['retired_instruction_tags'] = [0, 77]
changed = json.dumps(other, separators=(',', ':')).encode()


def reference(table, ok):
    (out/'tables/operation.json').write_bytes(table)
    target = out/'operation.rs'
    target.unlink(missing_ok=True)
    result = subprocess.run([exe], cwd=out, env=dict(os.environ, OUT_DIR=str(out)), capture_output=True)
    assert result.returncode == (0 if ok else 101), result.stderr[:300]
    assert target.exists() == ok
    return target.read_bytes() if ok else b''


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


want = reference(raw, True)
assert want == (s/'operation.rs').read_bytes()
variant = reference(changed, True)
reverse = json.dumps(dict(reversed(list(json.loads(raw).items()))), separators=(',', ':')).encode()
sorted_keys = json.dumps(json.loads(raw), sort_keys=True).encode()
cases = [(raw, want, len(want)), (changed, variant, len(variant)),
         (reverse, reference(reverse, True), len(want)+1),
         (sorted_keys, reference(sorted_keys, True), len(want)+1),
         (raw, b'', len(want)-1), (raw, b'', 1)]
for before, after in [(b'0-or-1', b'0-or-2'), (b'tags": []', b'tags": [1]'),
                      (b'"Bool": 3', b'"Bool": 256'), (b'"tag": 12', b'"tag": 11')]:
    table = raw.replace(before, after, 1)
    cases.append((table, reference(table, False), len(want)))
# A separator, a quote or a missing member must never be repaired
# accidentally while normalizing the object order.
for table in (raw[1:], raw[:-2], raw+b'x', raw.replace(b'"magic":', b'"magic"', 1),
              raw.replace(b'"EXOP",', b'"EXOP"', 1), raw.replace(b'"magic"', b'"other"', 1),
              raw.replace(b'"EXOP"', b']', 1), raw.replace(b'"tag": 0,', b'', 1),
              raw.replace(b'"fields": [', b'"fields": [}', 1),
              raw.replace(b'"name": "Param"', b'"name": "Param', 1),
              raw.replace(b'"retired_instruction_tags": []', b'"retired_instruction_tags":', 1)):
    assert table != raw
    cases.append((table, reference(table, False), len(want)))

vectors = ''
for i, (data, expected, capacity) in enumerate(cases):
    vectors += f'''pub fn test_op_codegen_{i}() -> bool:
\tfacets no_gc, fuel
\tvar constants: FixedArray[u8,30000]=fixed_new()
\tvar abi: FixedArray[u8,30000]=fixed_new()
\tvar dst: FixedArray[u8,{capacity}]=fixed_new()
\tvar lens: FixedArray[u32,3]=fixed_new()
\tlens[0]=111
\tlens[1]=222
\tlens[2]=333
\tlet ok=op_codegen(raw: {literal(data)}, edit constants: constants.as_mut_slice(), edit abi: abi.as_mut_slice(), edit dst: dst.as_mut_slice(), edit lengths: lens.as_mut_slice())
'''
    if expected:
        vectors += f'''\tif not ok or lens[0]==111 or lens[1]==222 or lens[2]!={len(expected)}: return false
\treturn dst.as_slice().eq_at(0, {literal(expected)})
'''
    else:
        vectors += '\treturn not ok and lens[0]==111 and lens[1]==222 and lens[2]==333\n'

vectors += f"""pub fn test_op_codegen_lengths() -> bool:
\tfacets no_gc, fuel
\tvar constants: FixedArray[u8,30000]=fixed_new()
\tvar abi: FixedArray[u8,30000]=fixed_new()
\tvar dst: FixedArray[u8,{len(want)}]=fixed_new()
\tvar lens: FixedArray[u32,2]=fixed_new()
\treturn not op_codegen(raw: {literal(raw)}, edit constants: constants.as_mut_slice(), edit abi: abi.as_mut_slice(), edit dst: dst.as_mut_slice(), edit lengths: lens.as_mut_slice())
"""
assert vectors == Path('oracle/codegen-vectors.lsrk').read_text()
# The source sweep exposed a second kind of short buffer. End exactly
# where the first upper-case limit name would be stored.
boundary = want.index(b'MAX_FIELDS') + len(b'MAX_')
vectors += f"""pub fn test_op_codegen_limit_capacity() -> bool:
\tfacets no_gc, fuel
\tvar constants: FixedArray[u8,30000]=fixed_new()
\tvar abi: FixedArray[u8,30000]=fixed_new()
\tvar dst: FixedArray[u8,{boundary}]=fixed_new()
\tvar lens: FixedArray[u32,3]=fixed_new()
\tlet ok=op_codegen(raw: {literal(raw)}, edit constants: constants.as_mut_slice(), edit abi: abi.as_mut_slice(), edit dst: dst.as_mut_slice(), edit lengths: lens.as_mut_slice())
\treturn not ok and lens[0]==0 and lens[1]==0 and lens[2]==0
"""
path = s/'codegen_tests.lsrk'
path.write_text((s/'table.lsrk').read_text() + vectors)
answer = subprocess.check_output([os.environ['LASER'], 'test', str(path), '--json'])
(s/'codegen.json').write_bytes(answer)
assert completed(json.loads(answer), path)['passed'] == len(cases)+2

# Keep a reader-dispatch error in the gate independently of the sample.
source = path.read_text()
assert source.count('b"::read(input)?"') == 1
path.write_text(source.replace('b"::read(input)?"', 'b"::write(input)?"'))
mutant = subprocess.run([os.environ['LASER'], 'test', str(path), '--json'], capture_output=True)
(s/'codegen_mutation.json').write_bytes(mutant.stdout)
assert mutant.returncode == 1 and completed(json.loads(mutant.stdout), path)['failed'] >= 2

line = 'if n<dst.len: dst[n]=c\n'
assert source.count(line) == 1
path.write_text(source.replace(line, line.replace('<', '<=')))
mutant = subprocess.run([os.environ['LASER'], 'test', str(path), '--json'], capture_output=True)
(s/'limit_mutation.json').write_bytes(mutant.stdout)
failure = completed(json.loads(mutant.stdout), path)
assert mutant.returncode == 1 and any(row['test'] == 'test_op_codegen_limit_capacity'
                                      for row in failure['failures'])
