"""Record detaching a session and polling both layout queues."""
import json
import os
from pathlib import Path
import struct
from sides import literal


def capture(c, adapted=False):
    src = c.rust / 'engine/core-engine/src'
    code = (src / 'lib.rs').read_text()
    viewport = (src / 'viewport.rs').read_text()
    start = viewport.index('pub(super) fn after(')
    after = viewport[start:viewport.index('\n}\n', start)+2]
    fixture = Path('engine/oracle/retire.rs').read_text().replace(
        '// AFTER', after.removeprefix('pub(super) '))
    methods = []
    for name, first in (('layout_take', 'pub fn take_layout_retirement('),
                        ('retire', 'fn retire_step(&mut self)')):
        start = code.index('    ' + first)
        stop = code.index('\n    }', start)+6
        methods.append(Path('oracle/adapter', name + '.rs').read_text() if adapted else code[start:stop])
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
    source = c.scratch / ('ce_retire_k.rs' if adapted else 'ce_retire.rs')
    source.write_text(fixture.replace('    // PINNED_METHODS', '\n'.join(methods)))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = list(map(json.loads, Path('engine/oracle/retire.jsonl').read_text().splitlines()))
    assert len(rows) == 128
    data = bytearray()
    for flags, first, second, *events in rows:
        assert len(events)%2 == 0 and 4 <= len(events) <= 18
        data.extend([flags, first, second, len(events)//2])
        for order, state in zip(events[::2], events[1::2]):
            data.extend(struct.pack('<HB', order, state))
    return Path('engine/oracle/retire_test.lsrk').read_text().replace('RETIRE_TRACES', literal(data))


def mutations():
    return [
        ('release cursor', 'if prior>1: return 0\n\tif prior==0 and session', 'if prior>=1: return 0\n\tif prior==0 and session'),
        ('unclaimed layout', 'if not closed: return 2', 'if closed: return 2'),
        ('retired chain', 'if acquired: return 4', 'if not acquired: return 4'),
        ('layout wait', 'if ready: return 4\n\t\treturn 6', 'if ready: return 4\n\t\treturn 5'),
        ('layout release', 'if ready: return 4\n\t\treturn 6', 'if ready: return 5\n\t\treturn 6'),
    ]
