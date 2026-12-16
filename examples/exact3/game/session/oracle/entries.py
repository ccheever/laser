"""R9: list the adapter's entries and the K calls each one adds.

oracle/adapter/prepare.py edits a private copy of the Rust crate in order.
Running it against a scratch copy while recording every file write gives
one entry per write: the file, and the ffi::gs_* names its new text calls
that the text before it did not. An entry that adds no K call is support
(an import, a visibility change, a removed helper).

The integrated run records the exact set of K exports the unchanged suites
call (runtime.record). check.py requires that set to equal
oracle/abi-observed.txt. An entry is refused (R9) when it adds a call that
no other entry adds and the suites observe it: reverting that entry to the
Rust body drops the call, the observed set changes and the check fails.
"""
from pathlib import Path
import re, runpy, shutil, sys, tempfile

CALL = re.compile(r'\b(gs_\w+)\s*\(')

def entries(rust_game):
    """Run prepare.py on a scratch copy; return [(index, file, added calls)]."""
    found = []
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp)
        src = rust_game/'session'
        shutil.copytree(src, dest/'game/session', ignore=shutil.ignore_patterns('target'))
        shutil.copytree(rust_game/'hosted', dest/'game/hosted', ignore=shutil.ignore_patterns('target'))
        (dest/'game/input/src').mkdir(parents=True)
        (dest/'game/input/src/k.rs').write_text('')
        root = dest/'game/session'
        original = Path.write_text
        def record(path, text, *a, **k):
            path = Path(path)
            before = path.read_text() if path.exists() else ''
            added = set(CALL.findall(text)) - set(CALL.findall(before))
            try:
                name = str(path.relative_to(root))
            except ValueError:
                name = str(path)
            found.append((len(found), name, sorted(added)))
            return original(path, text, *a, **k)
        copy = shutil.copyfile
        def copied(a, b, *x, **y):
            before = Path(b).read_text() if Path(b).exists() else ''
            result = copy(a, b, *x, **y)
            added = set(CALL.findall(Path(b).read_text())) - set(CALL.findall(before))
            found.append((len(found), str(Path(b).relative_to(root)), sorted(added)))
            return result
        Path.write_text, shutil.copyfile = record, copied
        argv = sys.argv
        try:
            sys.argv = ['prepare.py', str(rust_game.parent), str(dest)]
            runpy.run_path('oracle/adapter/prepare.py', run_name='__main__')
        finally:
            Path.write_text, shutil.copyfile, sys.argv = original, copy, argv
    return found

def audit(rust_game, observed):
    rows = entries(rust_game)
    calling = [r for r in rows if r[2]]
    owners = {}
    for i, _, names in calling:
        for n in names:
            owners.setdefault(n, set()).add(i)
    refused, unrefused = [], []
    for i, name, names in calling:
        unique = [n for n in names if owners[n] == {i} and n in observed]
        (refused if unique else unrefused).append(dict(entry=i, file=name, calls=names, unique=unique))
    return dict(entries=len(rows), calling=len(calling), support=len(rows)-len(calling),
                refused=len(refused), unrefused=unrefused)

if __name__ == '__main__':
    import os
    game = Path(os.environ['RUST_TREE']).resolve()/'game'
    observed = set(Path('oracle/abi-observed.txt').read_text().split())
    result = audit(game, observed)
    for row in result['unrefused']:
        print('UNREFUSED', row)
    print({k: v for k, v in result.items() if k != 'unrefused'})
