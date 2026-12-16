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


NAV = ('nodes','handlers','bindings','args','actions','inputs','want')


def navigation(row):
    for name in NAV:
        data = b''.join(int(x).to_bytes(4, 'little') for x in row[name])
        yield f'var {name}: FixedArray[u32,{max(1,len(row[name]))}]=fixed_new()'
        yield f'if not web_hint_test_words(b: {literal(data)}, edit dst: {name}.as_mut_slice()): return false'
    yield f'let code={literal(bytes(row["code"]))}'
    take = lambda n: f'{n}: {n}.as_slice().take({len(row[n])})'
    tables = ', '.join(take(n) for n in NAV[:-1])
    yield f'return web_nav_test_all({take("want")}, router: {row["router"]}, {tables}, code:)'


def words(name, values):
    data = b''.join(int(x).to_bytes(4, 'little') for x in values)
    yield f'var {name}: FixedArray[u32,{max(1,len(values))}]=fixed_new()'
    yield f'if not web_hint_test_words(b: {literal(data)}, edit dst: {name}.as_mut_slice()): return false'


def zeros(name, n):
    yield f'var {name}: Arena[u8]=arena_new(0)'
    yield f'if not web_hint_test_zeros(n: {n}, edit dst: {name}): return false'


def carries(row):
    yield from words('want', row['want'])
    yield f'return web_addr_test_carries(want: want.as_slice().take({len(row["want"])}))'


def properties(row):
    for i, (id, name) in enumerate(zip(row['ids'], row['names'])):
        yield f'if web_address_property(index: {i})!={id}: return false'
        yield from zeros(f'name{i}', len(name)+4)
        yield f'if web_address_property_name(id: {id}, edit dst: name{i}.as_mut_slice())!={len(name)}: return false'
        yield f'if not name{i}.as_slice().eq_at(0, {literal(name.encode())}): return false'
    yield f'if web_address_property(index: {len(row["ids"])})!=PLAN_NONE: return false'
    yield 'var none: FixedArray[u8,16]=fixed_new()'
    yield 'return web_address_property_name(id: 0, edit dst: none.as_mut_slice())==-1'


def urls(row):
    for name in ('fetches', 'parts', 'names'):
        yield from words(name, row[name])
    yield f'let text={literal(bytes(row["text"]))}'
    most = max([row['fetches'][i*5+4] for i in range(len(row['fetches'])//5)] or [0])
    yield f'var mark: FixedArray[u8,{max(1,most)}]=fixed_new()'
    want = row['want']
    yield f'var dst: FixedArray[u32,{max(1,len(want))}]=fixed_new()'
    args = (f'fetches: fetches.as_slice().take({len(row["fetches"])}), parts: parts.as_slice().take({len(row["parts"])}), '
            'text:, edit mark: mark.as_mut_slice()')
    yield f'let n=web_url_arguments({args}, edit dst: dst.as_mut_slice())'
    if row['error']:
        error = row['error'].encode()
        yield 'if n>-2: return false'
        yield 'let i=as_u32(-2-n)'
        yield f'if i*2+1>={len(row["names"])}: return false'
        yield 'let source=text.tail(names[i*2]).take(names[i*2+1])'
        yield from zeros('message', len(error)+8)
        yield f'if web_url_template_refusal(source:, edit dst: message.as_mut_slice())!={len(error)}: return false'
        yield f'return message.as_slice().eq_at(0, {literal(error)})'
        return
    yield f'if n!={len(want)}: return false'
    for i, x in enumerate(want):
        yield f'if dst[{i}]!={x}: return false'
    if want:
        # One word short of the map refuses the whole result.
        yield f'var short: FixedArray[u32,{max(1,len(want)-1)}]=fixed_new()'
        if len(want) == 1:
            raise ValueError('a map entry has at least two words')
        yield f'if web_url_arguments({args}, edit dst: short.as_mut_slice())!=-1: return false'
    yield 'return true'


def findings(row):
    leaks = row['leaks']
    yield from words('leaks', leaks)
    yield from words('words', row['words'])
    yield f'let text={literal(bytes(row["text"]))}'
    yield f'var keep: FixedArray[u32,{max(1,len(leaks)//4)}]=fixed_new()'
    yield f'if web_address_unique(leaks: leaks.as_slice().take({len(leaks)}), edit keep: keep.as_mut_slice())!={len(row["want"])}: return false'
    size = max([len(m.encode()) for m in row['want']] or [0])+8
    for k, message in enumerate(row['want']):
        m = message.encode()
        yield from zeros(f'field{k}', size)
        yield from zeros(f'sink{k}', size)
        yield from zeros(f'out{k}', size)
        yield (f'if web_addr_test_message(i: keep[{k}], leaks: leaks.as_slice().take({len(leaks)}), '
               f'words: words.as_slice().take({len(row["words"])}), text:, edit field: field{k}.as_mut_slice(), '
               f'edit sink: sink{k}.as_mut_slice(), edit dst: out{k}.as_mut_slice())!={len(m)}: return false')
        yield f'if not out{k}.as_slice().eq_at(0, {literal(m)}): return false'
    for k, hint in enumerate(row['hints']):
        h = hint.encode()
        yield from zeros(f'hint{k}', len(h)+4)
        yield f'if web_address_hint(edit dst: hint{k}.as_mut_slice())!={len(h)}: return false'
        yield f'if not hint{k}.as_slice().eq_at(0, {literal(h)}): return false'
    yield 'return true'


def credential(row):
    for name in ('handlers', 'actions', 'events'):
        yield from words(name, row[name])
    args = ', '.join(f'{n}: {n}.as_slice().take({len(row[n])})' for n in ('handlers', 'actions', 'events'))
    yield f'return web_address_credential_events({args})=={"true" if row["want"] else "false"}'


# The shared plan view's word tables, then attach's other word inputs.
VIEW = ('nodes', 'regions', 'arms', 'bindings', 'handlers', 'actions', 'strs')
MORE = ('events', 'inputs', 'windowed', 'baked')


def payloads(row):
    for name in VIEW+MORE+('fields', 'seeds', 'requests'):
        yield from words(name, row[name])
    yield f'let code={literal(bytes(row["code"]))}'
    yield f'let text={literal(bytes(row["text"]))}'
    yield f'let component={literal(bytes(row["component"]))}'
    take = lambda n: f'{n}: {n}.as_slice().take({len(row[n])})'
    yield f'if web_address_credential_events({take("handlers")}, {take("actions")}, {take("events")})!={"true" if row["credential"] else "false"}: return false'
    seeds = row['seeds']
    yield f'var sown: FixedArray[u32,{max(1,len(seeds))}]=fixed_new()'
    tables = ', '.join(take(n) for n in ('nodes', 'regions', 'arms', 'bindings', 'handlers', 'actions', 'inputs'))
    yield f'if web_address_seeds({take("fields")}, {tables}, edit dst: sown.as_mut_slice())!={len(seeds)}: return false'
    for i, x in enumerate(seeds):
        yield f'if sown[{i}]!={x}: return false'
    if not row['attached']:
        yield 'return true'
        return
    count = len(row['nodes'])//8
    n = len(row['requests'])//6
    yield f'var select: FixedArray[u32,{max(1,count)}]=fixed_new()'
    yield f'var got: FixedArray[u32,{max(1,n*5)}]=fixed_new()'
    view = ', '.join(take(x) for x in VIEW)
    more = ', '.join(take(x) for x in MORE)
    want = -2 if row['error'] == 'a windowed scroll record needs its keyed list' else n*5
    if row['error'] and want != -2:
        raise ValueError(f'{row["name"]}: unexpected error {row["error"]}')
    yield f'let n=web_address_attach({view}, code:, text:, {more}, component:, edit select: select.as_mut_slice(), edit dst: got.as_mut_slice())'
    yield f'if n!={want}: return false'
    if want == -2:
        yield 'return true'
        return
    yield f'return web_pay_test_requests(got: got.as_slice().take({n*5}), want: {take("requests")[len("requests: "):]}, {take("bindings")})'


def replay(root, ops=None):
    """All vector rows as K tests, or only rows whose op is in ops. The
    direct K tests of refusal.lsrk are always included."""
    lines = []
    for i, text in enumerate((root/'oracle/vectors.jsonl').read_text().rstrip('\n').split('\n')):
        row = json.loads(text)
        op = row['op']
        if ops is not None and op not in ops:
            continue
        lines.append(f'pub fn test_web_facts_{op}_{i}() -> bool:')
        gen = {'branch':branch,'mark':mark,'hints':hints,'navigation':navigation,'carries':carries,'properties':properties,'urls':urls,'findings':findings,'credential':credential,'payloads':payloads}.get(op)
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
