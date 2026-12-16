"""Name what each committed mutation sweep was computed on.

oracle/kmutate/inputs.tsv holds, per K file, the compiler the sweep ran
under and a SHA-256 of everything its replay command read: the K file, the
other K files and vendored files joined with it, the K tests, the vector
lines the replay runs ('#adapter' lines are read only through the adapter)
and replay.py. A sweep whose inputs have changed since is not evidence, so the
check refuses it until the file is swept again."""
import hashlib
from pathlib import Path

def inputs(name):
    digest = hashlib.sha256()
    files = [Path(name+'.lsrk'), Path('order')]
    files += sorted(Path('vendor').rglob('*.lsrk'))
    files += [Path(x+'.lsrk') for x in Path('order').read_text().split()]
    files += [Path('oracle')/x for x in ('test.lsrk', 'edges.lsrk', 'vectors.txt', 'replay.py')]
    for path in files:
        if path.is_file():
            data = path.read_bytes()
            if path.name == 'vectors.txt':
                # The replay skips '#adapter' lines, which only the adapter reads.
                data = b''.join(l for l in data.splitlines(True) if not l.startswith(b'#'))
            digest.update(str(path).encode()+b'\0'+data+b'\0')
    return digest.hexdigest()

def verify():
    rows = [line.split('\t') for line in Path('oracle/kmutate/inputs.tsv').read_text().splitlines()[1:]]
    swept = {row[0] for row in rows}
    implementation = {x for x in Path('order').read_text().split() if not x.startswith('vendor/')}
    if swept != implementation:
        raise SystemExit(f'mutation sweeps {sorted(swept)} differ from K files {sorted(implementation)}')
    result = {}
    for name, compiler, sha in rows:
        if not Path(f'oracle/kmutate/{name}.tsv').is_file():
            raise SystemExit('missing mutation sweep '+name)
        if inputs(name) != sha:
            raise SystemExit(f'the mutation sweep of {name}.lsrk was computed on other inputs: sweep it again')
        result[name] = dict(compiler=compiler, inputs=sha)
    return result

if __name__ == '__main__':
    import sys
    for name in sys.argv[1:]:
        print(name, inputs(name), sep='\t')
