"""Name what each recorded mutation sweep was computed on, and check it.

The sweep command (oracle/mutate.py FAMILY...) compiles one program: the
replay calls of those families' vectors, their private tests, and the
closure of every K declaration they reach, vendored base and libm
included. A row of oracle/kmutate.tsv is identified by the hash of that
program as the unchanged tree builds it, the whole swept K file (faults
outside the closure count too), the families and the compiler pin the
sweep ran under. A row holds while the hash matches. A row carried from
an older pin stays valid for the pin it names (STEER: a file whose K,
vectors and tests did not change keeps its sweep).

usage: sweep_hash.py hash [DIR] FILE PIN FAMILY...  print the hash for a row
       sweep_hash.py verify                         check every row and coverage
"""
import hashlib
import importlib.util
import os
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True


def program(root, families):
    """The source mutate.py would compile, built by mutate.py itself."""
    oracle = root / 'oracle'
    spec = importlib.util.spec_from_file_location('witness', oracle / 'witness.py')
    witness = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(witness)
    seen = []
    def capture(work, name, source):
        seen.append(source)
        return 0, '1/1 passed'
    witness.run = capture
    saved = sys.modules.get('witness'), sys.argv, os.getcwd(), sys.stdout
    sys.modules['witness'] = witness
    sys.argv = [str(oracle / 'mutate.py')] + list(families)
    os.chdir(root)
    sys.stdout = open(os.devnull, 'w')
    fd = os.dup(1)
    os.dup2(sys.stdout.fileno(), 1)
    try:
        exec(compile((oracle / 'mutate.py').read_text(), 'mutate.py', 'exec'), {'__name__': '__main__'})
    finally:
        os.dup2(fd, 1)
        os.close(fd)
        sys.stdout.close()
        sys.modules['witness'], sys.argv, cwd, sys.stdout = saved
        os.chdir(cwd)
    assert len(seen) == 1
    return seen[0]


def digest(root, file, pin, families):
    h = hashlib.sha256()
    for name, data in (('pin', pin), ('families', ' '.join(families)),
                       ('file', (root / file).read_text()), ('program', program(root, families))):
        data = data.encode()
        h.update(b'%s %d\n' % (name.encode(), len(data)))
        h.update(data)
    return h.hexdigest()[:16]


def implementation(path):
    text = path.read_text()
    names = re.findall(r'^(?:pub )?fn (\w+)', text, re.M)
    return any(not name.startswith('test_') for name in names) or re.search(r'^(?:pub )?(?:const|record) ', text, re.M)


def main():
    root = Path(__file__).resolve().parents[1]
    if sys.argv[1] == 'hash':
        args = sys.argv[2:]
        if Path(args[0]).is_dir():
            root = Path(args.pop(0)).resolve()
        print(digest(root, args[0], args[1], args[2:]))
        return
    lines = (root / 'oracle' / 'kmutate.tsv').read_text().splitlines()
    col = {name: i for i, name in enumerate(lines[0].split('\t'))}
    seen, problems, current = set(), [], 0
    for line in lines[1:]:
        row = line.split('\t')
        file, pin, want = row[col['file']], row[col['compiler_pin']], row[col['hash']]
        families = row[col['families']].split()
        seen.add(file)
        got = digest(root, file, pin, families)
        if got == want:
            current += 1
        else:
            problems.append(f'{file}: recorded {want}, the tree gives {got}; sweep it again')
    for path in sorted(root.glob('*.lsrk')) + sorted(root.glob('shared/*.lsrk')):
        name = str(path.relative_to(root))
        if implementation(path) and not name.endswith('_tests.lsrk') and name not in seen:
            problems.append(f'{name}: implementation file without a sweep row')
    for item in problems:
        print('stale sweep:', item)
    print(f'{len(lines) - 1} sweep rows, {current} hashes current, {len(problems)} problems')
    sys.exit(1 if problems else 0)


if __name__ == '__main__':
    main()
