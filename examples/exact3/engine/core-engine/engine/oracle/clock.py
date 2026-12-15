"""Run the pinned turn suffix loop and the K driver over the same publisher."""
import json
import os
from pathlib import Path
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lifecycle.rs').read_text()
    start = code.index('    fn drive<T>(&mut self,')
    stop = code.index('    fn wake_verdict(', start)
    fixture = Path('engine/oracle/clock.rs').read_text()
    method = code[start:stop]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod k { include!(env!("CE_BINDINGS")); }\n'
        fixture = fixture.replace('spent_wakes: BTreeSet<u64>', 'spent_wakes: Vec<u64>')
        fixture = fixture.replace('probe.spent_wakes.into_iter().collect()', '''{
                    let n = probe.spent_wakes.first().copied().unwrap_or_default() as usize;
                    (0..n).map(|i| probe.spent_wakes[1+2*i]).collect()
                }''')
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        method = Path('oracle/adapter/clock.rs').read_text()
    source = c.scratch / ('ce_clock_k.rs' if adapted else 'ce_clock.rs')
    source.write_text(fixture.replace('    // PINNED_METHOD', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = Path('engine/oracle/clock.jsonl').read_text().splitlines()
    assert len(rows) == 338
    data = b''.join(struct.pack('<BBBBI', *json.loads(line)) for line in rows)
    return Path('engine/oracle/clock_test.lsrk').read_text().replace('CLOCK_VECTORS', literal(data))
