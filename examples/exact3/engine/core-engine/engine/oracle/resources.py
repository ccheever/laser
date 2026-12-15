"""Compare lazy resource reads, decodes, seeded retries and installation."""
import json
import os
from pathlib import Path
import struct
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
    kept = (c.rust / 'engine/core-data/src/kept.rs').read_text()
    fixture = Path('engine/oracle/resources.rs').read_text()
    predicates = kept[kept.index('pub fn kept_declared('):kept.index('/// Whether resource `i`\'s declared HTTP')]
    fixture = fixture.replace('    // PINNED_PREDICATES', predicates)
    flags = ['-Awarnings']
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        fixture += Path('oracle/adapter/detail.rs').read_text()
        flags += ['-L', c.abi, '-lstatic=lifecycle']
        methods = ''.join(Path('oracle/adapter', name+'.rs').read_text()
                          for name in ('resources', 'launch', 'open_kept'))
    else:
        methods = code[code.index('    pub fn open_kept_for_account('):code.index('    /// The refusal of the last resize')]
        methods += code[code.index('    fn open_kept('):code.index('    fn take_kept(')]
    source = c.scratch / ('ce_kept_k.rs' if adapted else 'ce_kept.rs')
    source.write_text(fixture.replace('    // PINNED_METHODS', methods))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    c.run(compiler, '--edition=2021', *flags, source, '-o', source.with_suffix(''))
    return c.run(source.with_suffix(''))


def tests():
    rows = Path('engine/oracle/resources.jsonl').read_text().splitlines()
    assert len(rows) == 960
    data = b''.join(struct.pack('<BBBBI', *json.loads(row)) for row in rows)
    return Path('engine/oracle/resources_test.lsrk').read_text().replace('RESOURCE_VECTORS', literal(data))


def mutations():
    return [
        ('empty image fast path', 'if need==1 or need==2:', 'if need==1:'),
        ('empty resource table', 'if count==0: return 0\n\t\treturn 4', 'if count==0: return 4\n\t\treturn 4'),
        ('resource length', 'index>=as_u64(count)', 'index>as_u64(count)'),
        ('resource flag', 'transient:,fetch:true,each:', 'transient:false,fetch:true,each:'),
        ('resource each', 'transient:,fetch:true,each:', 'transient:,fetch:true,each:0'),
        ('use fetch result', 'transient:,fetch:,each:): return 1', 'transient:,fetch:true,each:): return 1'),
        ('resource stride', 'return 6+2*index', 'return 5+2*index'),
        ('final resource', 'if index+1==as_u64(count): return 0', 'if index+1==as_u64(count): return 1'),
    ]
