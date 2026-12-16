"""Replay the additional group vectors and changes before a joined run."""
import json
import os
from pathlib import Path
import sys
import tempfile
import run
from records import with_operations


def program(group):
    folder = Path(group)
    tests, counts = run.generate((folder/'oracle/vectors.csv').read_text())
    sources = [folder/name for name in (folder/'oracle/sources.txt').read_text().splitlines()]
    imports = folder/'oracle/imports.txt'
    if imports.exists():
        sources += [Path(name) for name in imports.read_text().splitlines()]
    source = run.join(with_operations([Path('types.lsrk'), *sources]))
    replay = (folder/'oracle/replay.lsrk').read_text()+'\n'+'\n'.join(tests.values())
    return source, replay, counts


def check(group):
    folder = Path(group)
    source, replay, counts = program(group)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as root:
        work = run.work = Path(root)
        unit = work/'unit.lsrk'
        unit.write_text(source+'\n'+replay)
        passed = json.loads(run.run(run.laser, 'test', unit, '--json'))
        assert passed['ok'] and passed['passed'] == len(counts)
        print(counts, passed['arms'], flush=True)
        for target in ('native64', 'wasm32'):
            print(target, run.verify(unit, target), flush=True)
        wasm = work/'group.wasm'
        run.run(run.laser, 'build', unit, '--target=wasm32', '--release', '--lean', '-o', wasm)
        assert int(run.run('node','oracle/wasm.js',wasm)) == len(counts)
        prod = run.join(p for p in run.sources(run.manifest()) if p.as_posix() not in run.NATIVE)
        for line in (folder/'oracle/mutations.tsv').read_text().splitlines():
            label, name, old, new = line.split('\t')
            assert source.count(old) == prod.count(old) == 1, (name, old, prod.count(old))
            m = work/(name+'.lsrk')
            m.write_text(source.replace(old,new)+'\n'+replay)
            result = json.loads(run.run(run.laser, 'test', m, '--json', reject=True))
            assert result['failed'] and not result['ok'], result
            print(name, flush=True)


if __name__ == '__main__':
    check(sys.argv[1])
