"""Reproduce the grouped test's mapped padding rows and shorthand errors."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

NAME = 'grouped_class_padding_keeps_one_class_origin_and_refuses_computed_lists'


def capture(tree, out, env):
    tests = tree / 'engine/core-engine/tests'
    body = (tests / 'layout_env_1245/grouped.rs').read_text()
    start = body.index('#[test]\nfn ' + NAME + '(')
    test = body[start:body.index('\n}', start) + 2]
    marker = 'let nodes = json["nodes"].as_array().unwrap();'
    assert test.count(marker) == 1
    test = test.replace(marker, 'mapped(&src, &json);\n        ' + marker)
    marker = 'assert!(!json["nodes"]'
    assert test.count(marker) == 1
    test = test.replace(marker, 'mapped(&explicit, &json);\n            ' + marker)
    test = test.replace('contract::compile(&refused).err().unwrap().id', 'refused_group(&refused)')
    entry = tests / 'ce_grouped.rs'
    entry.write_text(Path('oracle/grouped.rs').read_text() + test)
    out.unlink(missing_ok=True)
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--features', 'development', '--test', 'ce_grouped']
    log = out.with_suffix('.log')
    try:
        with log.open('w') as stream:
            subprocess.run(command, cwd=tree, env=dict(env, CE_GROUPED=str(out)), stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
    finally:
        entry.unlink()
    assert f'test {NAME} ... ok' in log.read_text()
    rows = [json.loads(line) for line in out.read_text().splitlines()]
    assert len(rows) == 8 and sum(bool(r[2]) for r in rows) == 2
    return dict(command=' '.join(command), case='grouped::' + NAME,
                rows=len(rows), sha256=hashlib.sha256(out.read_bytes()).hexdigest())


def graph(src):
    import re
    import struct
    expr = re.search(r'padding=\((.+?) \+ (.+?)\)', src)
    pool = bytearray()
    nodes = bytearray(struct.pack('<IBIIII', 3, 3, 1, 2, 0, 0))
    for leaf in expr.groups():
        value = json.loads(leaf)
        text = value.encode() if isinstance(value, str) else bytes()
        nodes.extend(struct.pack('<BIIII', int(isinstance(value, str)), 0, 0, len(pool), len(text)))
        pool.extend(text)
    return nodes + pool


def project(lists):
    # The grouped lowerer takes absolute end and body offsets.
    import struct
    wire = bytearray()
    for attrs in lists:
        root = len(wire)
        wire.extend(bytes(9))
        for key in attrs:
            data = key.encode()
            end = len(wire) + 9 + len(data)
            wire.extend(struct.pack('<IIB', end, end, 2) + data)
        struct.pack_into('<IIB', wire, root, len(wire), root + 9, 0)
    return wire


def generate(trace):
    import re
    import struct

    def literal(data):
        return 'b"' + ''.join('\\x%02x' % byte for byte in data) + '"'

    code = Path('oracle/grouped.lsrk').read_text()
    cases = trace.read_text().splitlines()
    for i, line in enumerate(cases):
        src, rows, error, message = json.loads(line)
        assert 'listStyle="inset-grouped"' in src and 'width="100%"' in src
        left, right = re.search(r'class=\([^?]+\? (\w+) : (\w+)\)', src).groups()
        classes = re.findall(r'^style (\w+)[^\n]*:\n  ([\w-]+)=', src, re.M)
        names = b''.join(struct.pack('<I', len(k)) + k.encode() for k, _ in classes)
        attrs = re.findall(r'([\w-]+)=', re.search(r'\n      list (.+):', src)[1])
        tree = project([attrs] + [[key] for _, key in classes])
        # Only the list's authored padding rows enter this assertion.
        # The nested row's UA padding has the unrelated tag origin.
        expected = b''.join((key.replace('_', '-') + '\0' + origin + '\0').encode()
                            for key, origin in rows if origin != 'tag')
        refusal = (error + '\0' + message).encode() if error else b''
        args = [names, left.encode(), right.encode(), tree, graph(src), expected, refusal]
        code += f'\n@export_abi\nfn test_ce_grouped_{i}() -> bool:\n'
        code += '  return ce_geometry_grouped(' + ','.join(k + ':' + literal(data)
                 for k, data in zip(('names', 'left', 'right', 'x', 'graph', 'expected', 'refusal'), args)) + ')\n'
    return code, len(cases)


def run(work, trace):
    from clearance import kernel
    from replay import verify
    code, count = generate(trace)
    source = kernel(('cl_grouped_side_rows', 'cl_g_has', 'cl_styles_class_pairs',
                     'cl_styles_class_select', 'cl_origin_label', 'cl_styles_computed_list'))
    check = 'if held==0:'
    assert source.count(check) == 1
    mutant = source.replace(check, 'if held!=0:')
    return verify(work, 'grouped', source, code, count, mutant, 'reverse own-shorthand suppression')
