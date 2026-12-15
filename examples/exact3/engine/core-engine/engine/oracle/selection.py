"""Compare the stock product selection and projection failure with K."""
import json
import os
from pathlib import Path
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    fixture = Path('engine/oracle/selection.rs').read_text()
    metrics = (c.rust / 'kernel/schema/src/metrics.rs').read_text()
    def definition(name):
        start = metrics.index(name)
        return metrics[start:metrics.index('\n}', start) + 2]
    fixture = fixture.replace('// COLUMN', definition('#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum Column'))
    fixture = fixture.replace('// INDEX', definition('pub fn column_index('))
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
    assert len(rows) == 6 * 7 * 4 + 5
    tests = Path('engine/oracle/selection_test.lsrk').read_text()
    table = bytes(n for row in rows[:-5] for n in row)
    tests += '\n@export_abi\nfn test_ce_product_selection() -> bool:\n\tfacets fuel\n'
    tests += f'\tif not ce_test_columns({literal(table)}): return false\n'
    for url, detail in rows[-5:]:
        tests += f'\tif not ce_test_detail(tag:6,url:{literal(url)},expected:{literal(detail)}): return false\n'
    return tests + '\treturn true\n'


def mutations():
    return [
        ('metric range', 'if host>=6: return SC_NONE', 'if host>6: return SC_NONE'),
        ('metric fallback', 'sc_column_index(host)<<2', 'host<<2'),
        ('metric position', 'sc_column_index(host)<<2', 'sc_column_index(host)<<3'),
        ('host column', 'if not custom: actions=1', 'if custom: actions=1'),
        ('checked routes', 'if routes and linked: actions=', 'if routes or linked: actions='),
        ('viewport error', 'b"use a representable viewport', 'b"use a viewport'),
        ('font error', 'b"layout.font-range"', 'b"layout.font"'),
        ('tabs error', 'b"routes.tab: regenerate', 'b"routes: regenerate'),
        ('launch detail', 'last:b" launches at a location', 'last:b" at a location'),
        ('short detail', 'if n>dst.len: return n', 'if n>=dst.len: return n'),
    ]
