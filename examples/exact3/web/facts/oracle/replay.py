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


def hints(row):
    """Tables travel as little-endian byte literals decoded into arenas."""
    for name in ('regions','arms','nodes','bindings','strs','types','fields','derives','resources','routes'):
        data = b''.join(int(x).to_bytes(4, 'little') for x in row[name])
        yield f'var {name}: FixedArray[u32,{max(1,len(row[name]))}]=fixed_new()'
        yield f'if not web_hint_test_words(b: {literal(data)}, edit dst: {name}.as_mut_slice()): return false'
    want = row['want'].encode()
    yield f'let code={literal(bytes(row["code"]))}'
    yield f'let text={literal(bytes(row["text"]))}'
    yield 'var dst: Arena[u8]=arena_new(0)'
    yield f'if not web_hint_test_zeros(n: {len(want)+8}, edit dst:): return false'
    args = ', '.join(f'{n}: {n}.as_slice().take({len(row[n])})' for n in ('regions','arms','nodes','bindings','strs','types','fields','derives','resources','routes'))
    yield f'let n=web_list_hints({args}, code:, text:, edit dst: dst.as_mut_slice())'
    yield f'if n!={len(want)}: return false'
    if want:
        yield f'if not dst.as_slice().eq_at(0, {literal(want)}): return false'
        # One byte short of the object refuses the whole result.
        yield 'var short: Arena[u8]=arena_new(0)'
        yield f'if not web_hint_test_zeros(n: {len(want)-1}, edit dst: short): return false'
        yield f'if web_list_hints({args}, code:, text:, edit dst: short.as_mut_slice())!=-1: return false'
    yield 'return true'


def replay(root):
    lines = []
    for i, text in enumerate((root/'oracle/vectors.jsonl').read_text().rstrip('\n').split('\n')):
        row = json.loads(text)
        op = row['op']
        lines.append(f'pub fn test_web_facts_{op}_{i}() -> bool:')
        gen = {'branch':branch,'mark':mark,'hints':hints}.get(op)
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
    imports = {}
    bodies = []
    local = {Path(path).name for path in files} - {'types.lsrk'}
    for line in lines:
        if line.startswith('from '):
            file = line.split('"')[1]
            if file not in local:
                # Coalesce by module and name, as the joined build does.
                names = imports.setdefault(file, [])
                for name in line.split(' import ', 1)[1].partition('//')[0].split(','):
                    if name.strip() not in names:
                        names.append(name.strip())
        else:
            bodies.append(line)
    header = [f'from "{file}" import '+', '.join(names) for file, names in imports.items()]
    return '\n'.join(header+bodies)+'\n'


if __name__ == '__main__':
    print(module(Path('.'))+replay(Path('.')))
