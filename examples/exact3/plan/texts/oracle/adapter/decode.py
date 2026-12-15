"""Predecode a closed subset of Laser's scalar Wasm ABI for const evaluation.

Resolve only LEB immediates, exports and branch targets. No function runs
here. Unknown instructions or changes to the ABI fail the build.
"""
from io import BytesIO


def leb(f, signed=False):
    n = shift = 0
    while True:
        b = f.read(1)[0]
        n |= (b & 127) << shift
        shift += 7
        if b < 128:
            return n - (1 << shift) if signed and b & 64 else n


def chunk(f):
    return f.read(leb(f))


def code(body, argc):
    f = BytesIO(body)
    locals_count = argc + 1
    for _ in range(leb(f)):
        locals_count += leb(f)
        assert f.read(1)[0] in (126, 127)
    assert locals_count <= 16
    ops, blocks = [], []
    while True:
        op, arg = f.read(1)[0], 0
        if op == 2:  # void block
            assert f.read(1) == b'\x40'
            blocks.append([])
            continue
        if op == 11:
            if not blocks:
                assert not f.read()
                return ops
            for index in blocks.pop():
                ops[index][1] = len(ops)
            continue
        if op in (12, 13, 14):
            if op == 14:
                arg = leb(f)
                ops.append([op, arg])
            for _ in range(arg + 1):
                blocks[-1-leb(f)].append(len(ops))
                ops.append([13 if op == 13 else 12, None])
            continue
        if op in (32, 33, 34):
            arg = leb(f)
            assert arg < locals_count
        elif op in (65, 66):
            arg = leb(f, True) % (1 << (32 if op == 65 else 64))
        elif op in (41, 55):
            assert leb(f) <= 3
            arg = leb(f)
        elif op not in (27, 80, 81, 82, 84, 86, 88, 90, 106, 113, 116,
                        124, 125, 131, 133, 134, 136, 167, 173):
            raise ValueError(f'unsupported Wasm instruction {op:#x}')
        ops.append([op, arg])


def decode(path):
    f = BytesIO(path.read_bytes())
    assert f.read(8) == b'\0asm\1\0\0\0'
    sections = {}
    while key := f.read(1):
        sections[key[0]] = chunk(f)
    assert 2 not in sections  # no imports
    t = BytesIO(sections[1])
    types = []
    for _ in range(leb(t)):
        assert t.read(1) == b'\x60'
        types.append((chunk(t), chunk(t)))
    funcs = BytesIO(sections[3])
    signatures = [types[leb(funcs)] for _ in range(leb(funcs))]
    c = BytesIO(sections[10])
    bodies = [chunk(c) for _ in range(leb(c))]
    base, data = 0, b''
    if 11 in sections:
        d = BytesIO(sections[11])
        assert leb(d) == 1 and d.read(2) == b'\0\x41'
        base = leb(d, True)
        assert d.read(1) == b'\x0b'
        data = chunk(d)
    out = [f'const BASE: usize = {base};', f'const DATA: &[u8] = &{list(data)};']
    exports = BytesIO(sections[7])
    for _ in range(leb(exports)):
        name = chunk(exports).decode()
        kind, index = exports.read(1)[0], leb(exports)
        if kind or not name.startswith('laser_plan_texts_'):
            continue
        params, results = signatures[index]
        n = len(params)-1
        assert params == b'\x7e'*n + b'\x7f' and results == b'\x7f'
        ops = [tuple(pair) for pair in code(bodies[index], n)]
        ident = name[len('laser_plan_texts_'):].upper()
        out.append(f'pub(crate) const {ident}: Program<{n}> = Program(&{ops});')
    return '\n'.join(out) + '\n'
