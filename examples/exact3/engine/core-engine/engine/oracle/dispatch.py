"""Compare the order of every observable effect of a queued turn."""
import hashlib
import json
import os
from pathlib import Path
import struct
from sides import literal

base = Path('engine/oracle')
configs = ((), ('exact_back_fence_active',), ('exact_native',), ('exact_core_no_std',),
           ('exact_native', 'exact_core_no_std'), ('feature="development"',),
           ('exact_native', 'feature="development"', 'exact_back_fence_active'),
           ('exact_native', 'feature="development"', 'exact_back_fence_active', 'exact_core_product'))


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    start = code.index('    fn run(&mut self) -> Verdict {')
    stop = code.index('    fn sync(&mut self,', start)
    fixture = (base / 'dispatch.rs').read_text()
    method = code[start:stop]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        method = Path('oracle/adapter/run.rs').read_text()
    source = c.scratch / ('ce_dispatch_k.rs' if adapted else 'ce_dispatch.rs')
    source.write_text(fixture.replace('    // RUN', method))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    digests = []
    effects = []
    for i, cfg in enumerate(configs):
        options = [arg for option in cfg for arg in ('--cfg', option)]
        c.run(compiler, '--edition=2021', *flags, *options, source, '-o', source.with_suffix(''))
        result = c.run(source.with_suffix(''))
        stock = c.scratch / f'dispatch-{i}.jsonl'
        if adapted:
            original = stock.read_text()
            if result != original:
                for n, (a, b) in enumerate(zip(original.splitlines(), result.splitlines())):
                    if a != b:
                        raise AssertionError((cfg, n, a, b))
                raise AssertionError((cfg, len(result), len(original)))
        else:
            stock.write_text(result)
        rows = result.splitlines()
        assert len(rows) == 512 * 9 * 3
        digests.append(dict(cfg=cfg, rows=len(rows), sha256=hashlib.sha256(result.encode()).hexdigest()))
        if i == 6:
            for n, row in enumerate(rows):
                bits, tag, status, _, _, trace = json.loads(row)
                if tag >= 4 or n % 3 == 2:
                    continue
                assert len(effects) == bits * 8 + tag * 2 + n % 3
                order = 0
                for effect in trace:
                    if 8 <= effect <= 12:
                        order = 16 * order + effect
                effects.append(2 * order + int(status == 2))
    assert len(effects) == 4096
    return json.dumps(dict(digests=digests, effects=effects), separators=(',', ':')) + '\n'


def tests():
    effects = json.loads((base / 'dispatch.json').read_text())['effects']
    data = b''.join(struct.pack('<I', word) for word in effects)
    return (base / 'dispatch_test.lsrk').read_text().replace('CE_TARGET_ROWS', literal(data))


def mutations():
    return [
        ('shown kind', 'if supported: return 1', 'if not supported: return 1'),
        ('shown visibility', 'if previous==1 and not visible:', 'if previous==1 and visible:'),
        ('secure lookup', 'and native and not secure:', 'and native and secure:'),
        ('development aim', 'if previous<=2 and dev:', 'if previous<2 and dev:'),
        ('blocked visit', 'return not blocked and routed and has_visit', 'return routed and has_visit'),
        ('unlinked visit', 'return not blocked and routed and has_visit', 'return not blocked and has_visit'),
        ('missing visit', 'return not blocked and routed and has_visit', 'return not blocked and routed'),
    ]
