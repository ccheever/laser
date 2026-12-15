"""Generate K cases from checked-in rows, including original edit payloads."""
import json
from views import views
from pathlib import Path


def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def array(name, words):
    yield f'var {name}: FixedArray[u32,{max(1,len(words))}]=fixed_new()'
    for i, x in enumerate(words):
        if x:
            yield f'{name}[{i}]={x}'


def branch(row):
    name = row['name'].encode()
    data = name+bytes(row['body'])
    yield from array('defs', [0]*4*row['id']+[0,len(name),len(name),len(row['body'])])
    arg = literal(row['subject'])
    want = -1 if row['want'] is None else row['want']
    yield f'return web_baked_branch(subject: {arg}, data: {literal(data)}, derives: defs.as_slice())=={want}'


def mark(row):
    for field in ('derives', 'resources', 'regions'):
        yield from array(field, row[field])
    want = row['want']
    count = len(want)//3
    yield f'var dst: FixedArray[u32,{len(want)+1}]=fixed_new()'
    yield 'let data='+literal(row['data'])
    yield 'let selected='+literal(row['selected'])
    args = ('data:, derives: derives.as_slice(), resources: resources.as_slice(), '
            'regions: regions.as_slice(), selected:, edit dst: dst.as_mut_slice()')
    yield f'if web_baked_mark({args})!={count}: return false'
    for i, value in enumerate(want):
        yield f'if dst[{i}]!={value}: return false'
    for i, (name, body) in enumerate(row['edits']):
        index = i+len(row['derives'])//4
        value = next(v for _,v,k in zip(*[iter(want)]*3) if k == index)
        expected = name.encode()+bytes(body)+b'\x07'+index.to_bytes(4, 'little')+b'\x28'
        n = len(expected)
        yield f'var out{i}: FixedArray[u8,{n}]=fixed_new()'
        yield f'if web_baked_guard(value: {value}, id: {index}, edit dst: out{i}.as_mut_slice())!={n}: return false'
        yield f'if not out{i}.as_slice().eq_at(0, {literal(expected)}): return false'
    yield 'return true'


def replay(root):
    lines = []
    for i, text in enumerate((root/'oracle/vectors.jsonl').read_text().rstrip('\n').split('\n')):
        row = json.loads(text)
        op = row['op']
        lines.append(f'pub fn test_web_facts_{op}_{i}() -> bool:')
        gen = {'branch':branch,'mark':mark}.get(op)
        body = gen(row) if gen else views(row,array,literal)
        lines.extend('\t'+line for line in body)
    return '\n'.join(lines)+'\n'+(root/'oracle/refusal.lsrk').read_text()


def module(root, mutated=None):
    files = (root/'order').read_text().splitlines()
    # Sibling owners whose public functions facts calls. The joined build
    # already holds them; the standalone check inlines them unchanged.
    files += (root/'oracle/peers').read_text().splitlines()
    def source(name):
        base = mutated if mutated and '/' not in name else root
        return (base/name).read_text()
    lines = '\n'.join(map(source, files)).splitlines()
    imports = []
    bodies = []
    local = {Path(path).name for path in files} - {'types.lsrk'}
    for line in lines:
        if line.startswith('from '):
            if line.split('"')[1] not in local and line not in imports:
                imports.append(line)
        else:
            bodies.append(line)
    return '\n'.join(imports+bodies)+'\n'


if __name__ == '__main__':
    print(module(Path('.'))+replay(Path('.')))
