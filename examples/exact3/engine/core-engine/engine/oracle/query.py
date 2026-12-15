"""Replay the pinned sync method and its reader calls in four products."""
import json
import os
from pathlib import Path
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    start = code.index('    fn sync(&mut self, question: Question)')
    stop = code.index('    fn deliver(&mut self,', start)
    fixture = Path('engine/oracle/query.rs').read_text()
    method = code[start:stop]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        method = Path('oracle/adapter/sync.rs').read_text()
    source = c.scratch / ('ce_query_k.rs' if adapted else 'ce_query.rs')
    source.write_text(fixture.replace('    // SYNC', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    development = ['--cfg', 'feature="development"']
    for cfg in ([], development, development + ['--cfg', 'exact_core_product'],
                development + ['--cfg', 'exact_core_no_std']):
        c.run(compiler, '--edition=2021', *flags, *cfg, source, '-o', source.with_suffix(''))
        result += c.run(source.with_suffix(''))
    return result


def tests():
    lines = Path('engine/oracle/query.jsonl').read_text().splitlines()
    assert len(lines) == 2560
    data = b''.join(struct.pack('<BBBBBI', *json.loads(line)) for line in lines)
    return Path('engine/oracle/query_test.lsrk').read_text().replace('CE_QUERY_ROWS', literal(data))


def mutations():
    return [
        ('absent target', 'return 14\n\tif previous==7:', 'return 11\n\tif previous==7:'),
        ('source table', 'if found: return 19', 'if not found: return 19'),
        ('site result', 'if previous==8 or previous==17:', 'if previous==8 and previous==17:'),
        ('number result', 'if found: return 13', 'if not found: return 13'),
        ('resolve result', 'if found: return 15', 'if not found: return 15'),
        ('declaration result', 'if found: return 16', 'if not found: return 16'),
        ('missing development table', 'if found: return 17', 'if not found: return 17'),
    ]
