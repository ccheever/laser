"""Compare the five product settings against their pinned methods."""
import json
import os
from pathlib import Path
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    fixture = Path('engine/oracle/configure.rs').read_text()
    methods = code[code.index('    /// Opt-in native button'):code.index('    /// Open a session scoped')]
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        methods = Path('oracle/adapter/configure.rs').read_text()
    source = c.scratch / ('ce_configure_k.rs' if adapted else 'ce_configure.rs')
    source.write_text(fixture.replace('    // METHODS', methods))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    result = ''
    for extra in ([], ['--cfg', 'exact_canvas_images']):
        c.run(compiler, '--edition=2021', *flags, *extra, source, '-o', source.with_suffix(''))
        result += c.run(source.with_suffix(''))
    return result


def tests():
    rows = Path('engine/oracle/configure.jsonl').read_text().splitlines()
    assert len(rows) == 1280
    data = b''.join(bytes(json.loads(line)) for line in rows)
    return Path('engine/oracle/configure_test.lsrk').read_text().replace('SETTINGS', literal(data))


def mutations():
    return [
        ('button preference', 'prefs[0]=value', 'prefs[0]=0'),
        ('forward preference', 'if session: return 1\n\treturn 0\n\nfn ce_set_rooted',
         'if not session: return 1\n\treturn 0\n\nfn ce_set_rooted'),
        ('root preference', 'prefs[1]=value', 'prefs[1]=1'),
        ('root before open', 'prefs[1]=1', 'prefs[1]=0'),
        ('root open effect', 'prefs[1]=1\n\treturn 2', 'prefs[1]=1\n\treturn 0'),
        ('back guards', 'prefs[2]=1', 'prefs[2]=0'),
        ('canvas selection', 'if canvas: prefs[3]=value', 'if not canvas: prefs[3]=value'),
        ('invalid preference', 'if prefs[i]>1', 'if prefs[i]>2'),
    ]
