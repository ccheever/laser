"""Check the exact data and viewport admission predicates and table reads."""
import json
import os
from pathlib import Path
import struct
from sides import literal

base = Path('engine/oracle')


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-plan/src/admission_support.rs').read_text()
    fixture = (base / 'usage.rs').read_text()
    start = code.index('pub fn needs_data(')
    stop = code.index('/// Compile a complete', start)
    body = code[start:stop] + """
fn ce_usage(data: bool, plan: Option<&Plan>, used: &Counts) -> bool {
    match plan {
        Some(plan) => data && uses_data(plan, used),
        None => data && used.contains_key("resource.exactViewport"),
    }
}
"""
    engine = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    assert 'DATA && exact_core_plan::uses_data(plan, used)' in engine
    assert 'DATA && used.contains_key("resource.exactViewport")' in engine
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        body = Path('oracle/adapter/usage.rs').read_text()
    source = c.scratch / ('ce_usage_k.rs' if adapted else 'ce_usage.rs')
    source.write_text(fixture.replace('// PROBE', body))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = (base / 'usage.jsonl').read_text().splitlines()
    assert len(rows) == 1600
    data = b''.join(struct.pack('<BBBBBI', *json.loads(line)) for line in rows)
    return (base / 'usage_test.lsrk').read_text().replace('CE_USAGE_ROWS', literal(data))


def mutations():
    return [
        ('no data links', 'if not data: return 0\n\t\tif viewport:', 'if data: return 0\n\t\tif viewport:'),
        ('viewport query', 'if viewport: return 4', 'if viewport: return 2'),
        ('fetch short circuit', 'if present: return 1\n\t\tif prior==4', 'if not present: return 1\n\t\tif prior==4'),
        ('package prefix', 'package.eq_at(0,b"local/")', 'package.eq_at(0,b"local:")'),
        ('short package', 'package.len>=6', 'package.len>6'),
        ('send key', 'first:b"opcode.Send"', 'first:b"opcode.send"'),
        ('viewport key', 'first:b"resource.exactViewport"', 'first:b"resource.Viewport"'),
    ]
