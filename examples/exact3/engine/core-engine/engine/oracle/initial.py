"""Run initial_tests inputs against the unchanged K schema providers."""
import json
from pathlib import Path
import struct
import join
from sides import literal
from stack import driver

base = Path('engine/oracle')


def capture(c):
    root = c.rust / 'engine/core-engine/src'
    viewport = (root / 'viewport.rs').read_text()
    functions = []
    for name in ('measure_style', 'measure_paragraph'):
        start = viewport.index('fn ' + name + '(')
        functions.append(viewport[start:viewport.index('\n}', start)+2])
    line, = [line for line in (root / 'publication.rs').read_text().splitlines()
             if line.startswith('pub(super) const UNNAMED_CONTROL:')]
    functions.append(line.removeprefix('pub(super) '))
    src = c.scratch / 'ce_initial.rs'
    src.write_text((base / 'initial.rs').read_text().replace('// PINNED_DEFAULTS', '\n'.join(functions)))
    return driver(c, src)


def source():
    enums = join.join('vendor/kernel/schema/enums')
    edges = enums[enums.index('fn sc_over('):enums.index('fn sc_css_find(')]
    return join.base + edges + join.join('vendor/kernel/schema/text', 'vendor/kernel/schema/control')


def tests(text):
    rows = list(map(json.loads, text.splitlines()))
    assert len(rows) == 4
    data = b''.join(struct.pack('<28I', *r) for r in rows)
    return (base / 'initial.lsrk').read_text().replace('INITIAL_VECTORS', literal(data))


def compare(c):
    text = (base / 'initial.jsonl').read_text()
    assert capture(c) == text
    code = source()
    c.build('initial', code)
    entry = c.replay('initial', code, tests(text), [
        ('initial stretch', 'stretch:100.0', 'stretch:101.0'),
        ('initial clamp', 'clamp:0,overflow:0', 'clamp:1,overflow:0'),
        ('unnamed control', 'if sc_eq(a:role,b:b"switch"): return 1', 'if not sc_eq(a:role,b:b"switch"): return 1'),
        ('body size', 'size:16.0,weight:400', 'size:17.0,weight:400'),
    ])
    entry.update(cases=2, vectors=4)
    entry['commands'].append('rustc engine/oracle/initial.rs with pinned measurement and control declarations')
