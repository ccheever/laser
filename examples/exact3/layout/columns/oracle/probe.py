"""Small native replay for fault sweeps and function-entry accounting."""
from pathlib import Path
import lzma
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
    assert len(rows) == 79
    (cache/'frames').write_bytes(b''.join(rows))
    (cache/'gaps').write_bytes(lzma.open('oracle/gaps.xz').read())


def command(*args, **kw):
    subprocess.run(args, check=True, **kw)


def probe(directory, cover, owner):
    # Keep private calls in this translation unit. Use the same functions
    # and bytes as laser test, with a binary reader instead of K literals.
    src = joined(modules + ['oracle/replay', 'oracle/gaps', 'oracle/private', 'oracle/transitions',
                            'oracle/refusals', 'owner'])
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
    command(directory/'tests', cache/'frames', cache/'gaps', 'oracle/admission.txt', timeout=20)
    if owner:
        host(directory)
    if cover:
        hits = set((directory/'hits').read_text().splitlines())
        names = {name for p in Path('.').glob('*.lsrk')
                 for name in re.findall(r'^\s*fn (\w+)\(', p.read_text(), re.M)}
        print(len(hits & names), 'of', len(names), 'entered. Missing', sorted(names - hits))
        assert names <= hits, sorted(names-hits)
        (cache/'hits').write_text('\n'.join(sorted(names & hits))+'\n')


def host(d):
    import json
    from check import rust
    os.environ['COLUMNS_BINDINGS'] = str(d/'probe.rs')
    opts = json.loads((cache/'opts.json').read_text())
    body = (rust/'layout/columns/tests/hostile.rs').read_text() + '\n' + Path('oracle/cases.rs').read_text()
    # Add test-only calls for boundary values that need no giant allocation.
    import shutil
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
        import json
        from check import run, rust
        prepare()
        if 'owner' in sys.argv:
            (cache/'opts.json').write_text(json.dumps(libraries(run, rust, False)))
    else:
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            probe(Path(tmp), 'cover' in sys.argv, 'owner' in sys.argv)
