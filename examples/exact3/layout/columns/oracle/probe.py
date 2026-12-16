"""Small native replay for fault sweeps and function-entry accounting."""
from pathlib import Path
import json
import lzma
import shutil
import os
import re
import struct
import subprocess
import sys
import tempfile

from check import joined, modules, laser
from harvest import libraries

cache = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'columns-probe'
cache.mkdir(exist_ok=True, parents=True)


def bounded():
    with lzma.open('oracle/vectors.xz') as f:
        while first := f.read(1):
            name = first
            while (b := f.read(1)) != b'\0':
                name += b
            left, = struct.unpack('<Q', f.read(8))
            keep = True
            while left:
                words, = struct.unpack('<I', f.read(4))
                data = f.read(words*4)
                left -= len(data)+4
                if keep and (len(data) <= 16000 or name == b'a_cut_at_the_depth_boundary'):
                    yield struct.pack('<I', len(data))+data
                    keep = b'removed' not in name


def prepare():
    rows = list(bounded())
    assert rows
    (cache/'frames').write_bytes(b''.join(rows))
    with lzma.open('oracle/gaps.xz') as f:
        gaps = f.read()
    assert gaps and len(gaps) % 24 == 0
    (cache/'gaps').write_bytes(gaps)
    counts = [len(rows), len(Path('oracle/admission.txt').read_text().splitlines()), len(gaps)//24]
    (cache/'counts.json').write_text(json.dumps(counts))


def command(*args, **kw):
    subprocess.run(args, check=True, **kw)


def probe(directory, cover, owner):
    # Keep private calls in this translation unit. Use the same functions
    # and bytes as laser test, with a binary reader instead of K literals.
    src = joined(modules + ['oracle/replay', 'oracle/gaps', 'oracle/private', 'oracle/transitions',
                            'oracle/refusals', 'owner'])
    if cover:
        src += '\n'+joined(['oracle/codec'])
    cases = re.findall(r'^fn (test_lc_\w+)\(\) -> bool:', src, re.M)
    src = re.sub(r'^fn (test_lc_\w+|lc_replay|lc_gaps|lc_reject_case)\(',
                 r'@export_abi\nfn \1(', src, flags=re.M)
    (directory/'probe.lsrk').write_text(src)
    command(laser, 'build', 'probe.lsrk', '--owner', 'LcSolver',
            '--emit-abi', '.', '--lean', cwd=directory)
    code = (directory/'probe.c').read_text()
    if cover:
        pattern = r'^(?:static )?uint32_t laser_((?:lc_|__ko8_LcSolver_call_)\w+)\(.*\) \{'
        def mark(m):
            name = m[1].removeprefix('__ko8_LcSolver_call_')
            return m[0] + f'''
    static _Atomic int visited;
    if (!atomic_exchange(&visited, 1)) {{
        FILE *log = fopen(getenv("CALL_LOG"), "a");
        fprintf(log, "{name}\\n");
        fclose(log);
    }}'''
        code = '#include <stdatomic.h>\n#include <stdio.h>\n' + re.sub(pattern, mark, code, flags=re.M)
        os.environ['CALL_LOG'] = str(directory/'hits')
    (directory/'probe.c').write_text(code)
    cc = [os.environ.get('CC', 'clang'), '-std=c11', '-O0', '-ffp-contract=off']
    command(*cc, '-c', 'probe.c', '-o', 'probe.o', cwd=directory)
    tests = '\n'.join(f'assert(!laser_{name}(&ok) && ok);' for name in cases)
    (directory/'tests.c').write_text(Path('oracle/probe.c').read_text().replace('/*PRIVATE*/', tests))
    command(*cc, 'tests.c', 'probe.o', '-lm', '-o', 'tests', cwd=directory)
    counts = json.loads((cache/'counts.json').read_text())
    command(directory/'tests', cache/'frames', cache/'gaps', 'oracle/admission.txt',
            *map(str, counts), timeout=20)
    if owner:
        host(directory)
    if cover:
        codec(directory)
        hits = set((directory/'hits').read_text().splitlines())
        names = {name for p in [*Path('.').glob('*.lsrk'), Path('shared/columns_factory.lsrk')]
                 for name in re.findall(r'^\s*(?:pub )?fn (\w+)\(', p.read_text(), re.M)}
        print(len(hits & names), 'of', len(names), 'entered. Missing', sorted(names - hits))
        assert names <= hits, sorted(names-hits)
        (cache/'hits').write_text('\n'.join(sorted(names & hits))+'\n')


def codec(d):
    from check import rust
    stock = d/'stock'
    shutil.copytree(rust/'layout/columns/src', stock)
    with (stock/'lib.rs').open('a') as f:
        f.write('\n'+Path('oracle/codec.rs').read_text())
    opts = json.loads((cache/'opts.json').read_text())
    command('rustc', '--edition=2024', '--crate-name=columns_codec', '--crate-type=rlib',
            '-Copt-level=2', d/'probe.rs', '--out-dir', d, cwd=rust)
    command('rustc', *opts, '-Copt-level=2', stock/'lib.rs', '-C', 'link-arg='+str(d/'probe.o'),
            '--extern', 'columns_codec='+str(d/'libcolumns_codec.rlib'), '-o', d/'compare', cwd=rust)
    counts = subprocess.check_output([d/'compare'], text=True)
    valid, invalid = map(int, counts.split())
    assert valid >= 1_000_000 and invalid >= 1_000_000
    print('Resume', valid, 'accepted', invalid, 'refused')
    (cache/'codec.json').write_text(json.dumps(dict(accepted=valid, refused=invalid)))


def host(d):
    from check import rust
    os.environ['COLUMNS_BINDINGS'] = str(d/'probe.rs')
    opts = json.loads((cache/'opts.json').read_text())
    body = (rust/'layout/columns/tests/hostile.rs').read_text() + '\n' + Path('oracle/cases.rs').read_text()
    # Add test-only calls for boundary values that need no giant allocation.
    shutil.copytree('oracle/adapter', d/'adapter')
    with (d/'adapter/snapshot.rs').open('a') as f:
        f.write(Path('oracle/protocol.rs').read_text())
    (d/'host.rs').write_text(body + f'\n#[path="{d/"adapter/lib.rs"}"] mod exact_layout_columns;\n')
    command('rustc', '--test', *opts, d/'host.rs', '-C', 'link-arg='+str(d/'probe.o'),
            '-o', d/'host', cwd=rust)
    command(d/'host', '--test-threads=1', timeout=60)
    command(d/'host', '--ignored', 'a_static_anchor_uses_its_published_parent', timeout=60)


if __name__ == '__main__':
    if 'prepare' in sys.argv:
        from check import run, rust
        prepare()
        if 'owner' in sys.argv:
            (cache/'opts.json').write_text(json.dumps(libraries(run, rust, False)))
    else:
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            probe(Path(tmp), 'cover' in sys.argv, 'owner' in sys.argv)
