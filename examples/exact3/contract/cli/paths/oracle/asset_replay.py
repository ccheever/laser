"""Generate one K test for each public call made by the pinned Rust cases."""
from pathlib import Path


def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"'+''.join(chr(b) if 32 <= b < 127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'


def packed(strings):
    pool = bytearray()
    ends = bytearray()
    for s in strings:
        pool.extend(s.encode())
        ends.append(len(pool))
    return literal(pool), literal(ends)


def rows(data, kind):
    return [rest for key,*rest in data if key == kind]


def test(index, op, data):
    yield f'pub fn test_cli_asset_{index}() -> bool:'
    yield '\tfacets no_gc, fuel'
    files = {}
    for name,status,raw in rows(data,'file'):
        blob = b'' if raw=='-' else bytes.fromhex(raw)
        files[name] = blob
        yield f'\tif not cli_asset_input(raw: {literal(name)},data: {literal(blob)},terminal: {status}): return false'
    if op=='compile':
        (source,), = rows(data,'memory')
        yield f'\tif not cli_asset_memory({literal(bytes.fromhex(source))}): return false'
    else:
        assert 'app.contract' in files
    (native,), = rows(data,'native')
    if 'app.json' in files:
        dirs = sum(1<<i for i,d in enumerate(['android','linux','web','windows']) if d+'/Cargo.toml' in files)
        yield f'\tif not cli_asset_target(app: {literal(files["app.json"])},dirs: {dirs},native: {native}): return false'
    texts, visits, images = bytearray(), bytearray(), []
    for label,raw,*span in rows(data,'literal'):
        source = bytes.fromhex(raw)
        tag = ['','image source','video source','audio source','video poster'].index(label)
        visits.extend([tag,len(texts),len(texts)+len(source),*map(int,span)])
        texts.extend(source)
        if tag==1:
            images.append(source.decode())
    assert texts
    pool,ends = packed(images)
    names = [name for name, in rows(data,'watch')]
    want,offsets = packed(names)
    present = bytes(name in files for name in names) if op=='graph' else b''
    read,missing = [bytes(names.index(name) for name, in rows(data,kind)) for kind in ['read','consulted']]
    yield f'\tif not cli_asset_watches(pool: {pool},ends: {ends},expected: {want},offsets: {offsets},present: {literal(present)},files: {literal(read)},missing: {literal(missing)}): return false'
    if op=='compile':
        yield '\treturn true'
        return
    answers,observed = bytearray(),bytearray()
    svg = []
    for key,*row in data:
        if key in ['error','warning']:
            id_,line,raw = row
            msg = bytes.fromhex(raw)
            if id_=='lower-asset-path':
                assert key=='error'
                answers.extend([int(line),len(msg)])
                answers.extend(msg)
            else:
                assert id_=='lower-image-svg'
                svg.append((str(key=='error').lower(),msg))
    for key,*row in data:
        if key in ['image','unavailable']:
            source = row[0]
            name = source.removeprefix('./')
            observed.extend([len(source)])
            observed.extend(source.encode())
            if key=='unavailable':
                assert name not in files
                yield f'\tif not cli_asset_input(raw: {literal(name)},data: b"",terminal: 11): return false'
            else:
                blob = files[name]
                yield f'\tif cl_bundled_raster({literal(blob)})!={row[1]}: return false'
        if key=='parser':
            refused, raw = row
            reason = bytes.fromhex(raw)
            error,answer = svg.pop(0)
            if reason.startswith(b'invalid utf-8'):
                yield f'\tif not cli_asset_encoding(data: {literal(blob)},reason: {literal(reason)}): return false'
            yield f'\tif not cli_asset_svg(source: {literal(source)},detail: {literal(reason)},answer: {literal(answer)},native: {native},refused: {refused},error: {error}): return false'
    assert not svg
    yield f'\treturn cli_asset_visits(pool: {literal(texts)},encoded: {literal(visits)},answers: {literal(answers)},images: {literal(observed)})'


calls = []
cases = []
for line in Path('assets.tsv').read_text().splitlines():
    key,*row = line.split('\t')
    if key=='case':
        cases.append(row[0])
    elif key=='call':
        calls.append((cases[-1],row[0],[]))
    else:
        calls[-1][2].append((key,*row))
assert len(calls)==29 and len(set(cases))==13 and set(cases)=={name for name,_,_ in calls}
tests = [Path('asset_test.in').read_text()]
for i,(name,op,data) in enumerate(calls):
    tests.extend(['// '+name,*test(i,op,data),''])
Path('asset_test.lsrk').write_text('\n'.join(tests))
