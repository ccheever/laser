"""Compare the stock product selection and projection failure with K."""
import json
import os
from pathlib import Path
from sides import literal
from stack import boolean


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    fixture = Path('engine/oracle/selection.rs').read_text()
    start = code.index('        let links = Links {\n            // Explicit product metrics')
    stop = code.index('        let sample = sample(host.viewport)', start)
    body = code[start:stop]
    projection, = [line.strip().removeprefix('detail: ').removesuffix(',')
                   for line in code.splitlines() if 'launches at a location the table refuses' in line]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        fixture += Path('oracle/adapter/detail.rs').read_text()
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        body = Path('oracle/adapter/selection.rs').read_text()
        projection = 'ce_engine_detail(6, canonical)'
    source = c.scratch / ('ce_selection_k.rs' if adapted else 'ce_selection.rs')
    source.write_text(fixture.replace('    // SELECT', body).replace('/* PROJECTION */', projection))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = list(map(json.loads, Path('engine/oracle/selection.jsonl').read_text().splitlines()))
    assert len(rows) == 13
    tests = Path('engine/oracle/selection_test.lsrk').read_text()
    tests += '\n@export_abi\nfn test_ce_product_selection() -> bool:\n\tfacets fuel\n'
    for routes, custom, linked, style, checked in rows[:8]:
        flags = int(style == 8) | (int(checked == 19) << 1)
        assert style in (3, 8) and checked in (0, 19)
        tests += (f'\tif ce_product_selection(custom:{boolean(bool(custom))},routes:{boolean(bool(routes))},'
                  f'linked:{boolean(bool(linked))})!={flags}: return false\n')
    for url, detail in rows[8:]:
        tests += f'\tif not ce_test_detail(tag:6,url:{literal(url)},expected:{literal(detail)}): return false\n'
    return tests + '\treturn true\n'


def mutations():
    return [
        ('host column', 'if not custom: actions=1', 'if custom: actions=1'),
        ('checked routes', 'if routes and linked: actions=', 'if routes or linked: actions='),
        ('viewport error', 'b"use a representable viewport', 'b"use a viewport'),
        ('font error', 'b"layout.font-range"', 'b"layout.font"'),
        ('tabs error', 'b"routes.tab: regenerate', 'b"routes: regenerate'),
        ('launch detail', 'last:b" launches at a location', 'last:b" at a location'),
        ('short detail', 'if n>dst.len: return n', 'if n>=dst.len: return n'),
    ]
