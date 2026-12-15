"""Record post decisions and the effect order in all four builds."""
from pathlib import Path
import json
import os
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    start = code.index('    fn post(&mut self, event: Event)')
    stop = code.index('    #[cfg(not(exact_core_no_std))]\n    fn post_worker(', start)
    fixture = Path('engine/oracle/post.rs').read_text()
    method = code[start:stop]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        method = Path('oracle/adapter/post.rs').read_text()
    source = c.scratch / ('ce_post_k.rs' if adapted else 'ce_post.rs')
    source.write_text(fixture.replace('    // PINNED_METHOD', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    for native in ([], ['--cfg', 'exact_native']):
        for bare in ([], ['--cfg', 'exact_core_no_std']):
            c.run(compiler, '--edition=2021', *flags, *native, *bare, source, '-o', source.with_suffix(''))
            result += c.run(source.with_suffix(''))
    return result


def tests():
    rows = Path('engine/oracle/post.jsonl').read_text().splitlines()
    assert len(rows) == 640
    data = b''.join(struct.pack('<BBBBBI', *json.loads(line)) for line in rows)
    return Path('engine/oracle/post_test.lsrk').read_text().replace('POST_VECTORS', literal(data))
