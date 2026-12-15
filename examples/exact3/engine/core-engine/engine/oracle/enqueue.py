"""Compare bare engine queue admission and side effects with the pin."""
from pathlib import Path
import json
import os
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    start = code.index('    fn enqueue(&mut self, event: Event,')
    stop = code.index('    /// A widget can publish', start)
    fixture = Path('engine/oracle/enqueue.rs').read_text()
    method = code[start:stop]
    flags = ['-Awarnings', '--cfg', 'exact_core_no_std']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        method = method[:method.index('        #[cfg(exact_core_no_std)]')]
        method += Path('oracle/adapter/enqueue.rs').read_text()
    source = c.scratch / ('ce_enqueue_k.rs' if adapted else 'ce_enqueue.rs')
    source.write_text(fixture.replace('    // PINNED_METHOD', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    for native in ([], ['--cfg', 'exact_native']):
        c.run(compiler, '--edition=2021', *flags, *native, source, '-o', source.with_suffix(''))
        result += c.run(source.with_suffix(''))
    return result


def tests():
    rows = Path('engine/oracle/enqueue.jsonl').read_text().splitlines()
    assert len(rows) == 1536
    data = b''.join(bytes(json.loads(line)) for line in rows)
    return Path('engine/oracle/enqueue_test.lsrk').read_text().replace('ENQUEUE_VECTORS', literal(data))


def mutations():
    return [
        ('ring boundary', 'if size==16: return 5', 'if size==15: return 5'),
        ('security read', 'if native and not secure:', 'if native or not secure:'),
        ('schedule read', 'if data: return 2\n\t\treturn 4', 'if not data: return 2\n\t\treturn 4'),
        ('sample eligibility', 'scheduled and not clock_event', 'scheduled and clock_event'),
        ('absent sample', 'not clock_event and has_clock', 'not clock_event or has_clock'),
        ('sample commit', 'if prior==3: return 4\n\treturn 0', 'if prior==3: return 5\n\treturn 0'),
    ]
