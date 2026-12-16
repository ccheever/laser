"""Replay only the entries relevant to the K source under kmutate."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

import run
from dependencies import VENDOR

# Every payload below comes from the committed Rust outputs. The harness
# builds from the copy provided by kmutate, including the file it changes.
CASES = {
    'base/reduce': ('rounded distance walk', 'base/reduce base/work'),
    'base/work': ('counter fault walk', 'base/work base/reduce'),
    'base/present_work': ('present present_tags', 'base/present_work'),
    'base/component': ('identity entity list schema', 'base/component'),
    'base/column_stats': ('stats charges wide equalstats', 'base/column_stats base/page/layout'),
    'base/page/decode': ('address windows', 'base/page/table base/page/decode shared/slot'),
    'base/page/layout': ('layout generations', 'base/page/layout base/page/table'),
    'base/page/table': ('page_bits table marker generations', 'base/page/layout base/page/table'),
    'holds/refusal': ('advice', 'holds/refusal'),
    'store/allocator': ('alloc', 'store/allocator save/staged'),
    'marks/words': ('marks visible', 'marks/words store/allocator save/staged'),
    'paged/cursor': ('cursor', 'shared/loan paged/cursor paged/directory'),
    'paged/directory': ('cursor paged', 'shared/loan paged/cursor paged/directory'),
    'query/dense': ('dense query', 'query/dense query/mask'),
    'query/mask': ('query dense permute', 'query/dense query/mask'),
    'save/staged': ('alloc', 'store/allocator save/staged'),
    'save/column_codec': ('columns roots', 'save/column_codec'),
}


def portable(source):
    labels, paths = CASES[source]
    required = set(labels.split())
    entries, _ = run.generate(Path('oracle/base/vectors.csv').read_text())
    assert required <= entries.keys()
    sources = [Path(s+'.lsrk') for s in paths.split()]
    assert Path(source+'.lsrk') in sources
    if required.intersection(('charges', 'entity', 'advice', 'columns', 'roots', 'paged', 'cursor')):
        sources = VENDOR + sources
    parts = [run.join(['types.lsrk', *sources])]
    for name in ('base/replay', 'page/table', 'page/decode', 'life/replay', 'query/replay',
                 'holds/advice', 'save/replay', 'paged/replay'):
        text = Path('oracle', name+'.lsrk').read_text()
        functions = re.split(r'(?=^fn )', text, flags=re.M)
        if not any(f'fn gs_replay_{key}(' in text for key in required):
            continue
        for fn in functions:
            match = re.match(r'fn gs_replay_(\w+)\(', fn)
            if match and match[1] in entries and match[1] not in required:
                continue
            parts.append(fn)
    parts.extend(entries[key] for key in labels.split())
    return '\n'.join(parts)


def native(src, dest):
    assert src in {'base/page/directory', 'base/page/directory_owner', 'base/page/directory_bounded',
                   'base/page/slab', 'base/page/bounded', 'base/page/owner',
                   'base/ties', 'base/counters', 'base/bounded', 'base/owner',
                   'holds/stack', 'holds/bounded', 'holds/owner'}, src
    from owners import assemble
    from bounded import bounded
    group = 'ties'
    if src.startswith('base/page/'):
        group = 'slots' if src.startswith('base/page/directory') else 'page'
    if src.startswith('holds/'):
        group = 'holds'
    folder = Path('oracle')/group
    inputs = (folder/'vectors.csv').read_text()
    name, unit, _, _, tests, code, owner = assemble(
        group, inputs, Path('oracle/base/vectors.csv').read_text())
    if src.endswith(('directory_owner', '/owner')):
        root = dest/(unit+'.lsrk')
        root.write_text(owner)
        subprocess.run([os.environ['LASER'], 'build', root, '--owner', name, '--release',
                        '--lean', '--emit-abi', dest/'abi', '--static-lib', dest/'libsession.a'],
                       check=True)
        os.environ['STORE_OWNER'] = str(dest/'abi'/(unit+'.rs'))
        subprocess.run(['rustc', '--edition=2021', folder/'session.rs', '-L', str(dest),
                        '-l', 'static=session', '-o', dest/'replay'], check=True)
        subprocess.run([dest/'replay'], check=True)
        return None
    if src.endswith(('directory_bounded', '/bounded')):
        code, tests = bounded(group, code, tests)
    return code+'\n'+tests


def check(file):
    src = Path(file).with_suffix('').as_posix()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        group = Path(file).parts[0]
        extra = Path(group)/'oracle/sources.txt'
        if group == 'shared':
            root = Path(file).with_name(Path(file).stem+'_test.lsrk')
            if root.parent == Path("shared/core"):
                for p in [*root.parent.glob("*.lsrk"), Path("shared/kind.lsrk")]:
                    shutil.copyfile(p, Path(directory)/p.name)
                root = Path(directory)/root.name
            out = subprocess.run([os.environ['LASER'], 'test', root, '--json'], text=True, stdout=subprocess.PIPE)
            if out.returncode:
                sys.exit(out.returncode)
            assert json.loads(out.stdout)['passed'] > 0
            return
        if extra.exists() and Path(file).name in extra.read_text().splitlines():
            from local import program
            source, replay, _ = program(group)
            code = source+'\n'+replay
        else:
            code = portable(src) if src in CASES else native(src, Path(directory))
        if code is None:
            return
        root = Path(directory)/'check.lsrk'
        root.write_text(code)
        out = subprocess.run([os.environ['LASER'],'test',root,'--json'],
                             text=True, stdout=subprocess.PIPE)
        if out.returncode:
            print(out.stdout)
            sys.exit(out.returncode)
        result = json.loads(out.stdout)
        assert result['ok'] and result['passed'] > 0


if __name__ == '__main__':
    check(sys.argv[1])
