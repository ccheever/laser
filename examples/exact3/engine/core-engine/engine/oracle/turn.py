"""Compare journal, forget and live clock effects in eight build configurations."""
import json
import os
from pathlib import Path
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    fixture = Path('engine/oracle/turn.rs').read_text()
    methods = []
    for name, first, last in (
        ('turn', 'record_with_arrival(', '\n}\n'),
        ('forget', 'forget_turns(', '    fn retire_step('),
        ('live', 'live_clock(', '    fn deadline('),
    ):
        start = code.index('    fn ' + first)
        stop = code.index(last, start)
        methods.append(Path('oracle/adapter', name + '.rs').read_text() if adapted else code[start:stop])
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
    source = c.scratch / ('ce_turn_k.rs' if adapted else 'ce_turn.rs')
    source.write_text(fixture.replace('    // PINNED_METHODS', '\n'.join(methods)))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    for config in range(8):
        options = [] if config & 1 else ['--cfg', 'exact_core_no_std']
        if config & 2:
            options += ['--cfg', 'feature="development"']
        if config & 4:
            options += ['--cfg', 'exact_core_product']
        c.run(compiler, '--edition=2021', *flags, *options, source, '-o', source.with_suffix(''))
        result += c.run(source.with_suffix(''))
    return result


def tests():
    rows = Path('engine/oracle/turn.jsonl').read_text().splitlines()
    assert len(rows) == 256
    data = b''.join(struct.pack('<BBBBII', cfg, flags, verdict, clock, journal, forget)
                    for cfg, flags, verdict, journal, forget, clock in map(json.loads, rows))
    return Path('engine/oracle/turn_test.lsrk').read_text().replace('TURN_VECTORS', literal(data))


def mutations():
    return [
        ('development write count', 'if stage==2 and detail:', 'if stage==2 or detail:'),
        ('skip journal', 'if stage==2 or stage==3: return 4', 'if stage==2 or stage==3: return 5'),
        ('product detail', 'let detail=std and development and not product', 'let detail=std and development'),
        ('commit refusal clock', 'if std and (accepted or commit_refused):', 'if std and accepted:'),
        ('arm retirement', 'if stage==6: return 7', 'if stage==6: return 0'),
        ('forget prefix', 'if stage==1 and std and development', 'if stage==1 and std or development'),
        ('forget outcomes', 'if session: return 3', 'if not session: return 3'),
        ('retired clock', 'if retired: return 0', 'if not retired: return 0'),
        ('borrow clock', 'if std: return 1\n\treturn 2', 'if std: return 2\n\treturn 2'),
    ]
