"""Exercise the standard and bare direct-call methods at the pin."""
import json
import os
from pathlib import Path
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    fixture = Path('engine/oracle/direct.rs').read_text()
    methods = []
    for name, first, last in (
        ('deliver', 'deliver(', '    fn take_work('),
        ('resize', 'resize(', '    fn acknowledge('),
        ('deadline', 'armed_deadline(', '\n}\n'),
    ):
        start = code.index('    fn ' + first)
        stop = code.index(last, start)
        methods.append(Path('oracle/adapter', name + '.rs').read_text() if adapted else code[start:stop])
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
    source = c.scratch / ('ce_direct_k.rs' if adapted else 'ce_direct.rs')
    source.write_text(fixture.replace('    // PINNED_METHODS', '\n'.join(methods)))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    for flags2 in ([], ['--cfg', 'exact_core_no_std']):
        c.run(compiler, '--edition=2021', *flags, *flags2, source, '-o', source.with_suffix(''))
        result += c.run(source.with_suffix(''))
    return result


def tests():
    rows = Path('engine/oracle/direct.jsonl').read_text().splitlines()
    assert len(rows) == 100
    data = b''.join(bytes(json.loads(line)) for line in rows)
    return Path('engine/oracle/direct_test.lsrk').read_text().replace('DIRECT_TRACES', literal(data))


def mutations():
    return [
        ('direct authentication', 'if prior==0: return 1\n\t\tif prior==1: return 2+op', 'if prior==0: return 2+op\n\t\tif prior==1: return 2+op'),
        ('delivery choice', 'if prior==1: return 2+op', 'if prior==1: return 2'),
        ('idle resize', 'if idle: return 5', 'if not idle: return 5'),
        ('recorded resize', 'if op==3 and std: return 7', 'if op==3 and std: return 4'),
        ('armed deadline', 'if std: return 8\n\t\treturn 9', 'if not std: return 8\n\t\treturn 9'),
        ('post deadline', 'if std: return 10\n\t\treturn 11', 'if not std: return 10\n\t\treturn 11'),
    ]
