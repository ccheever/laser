"""Re-harvest private answers from the real web crate with test-only accessors."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess

import integrate as suite


def collect():
    root, work = suite.root, suite.work
    tree = work/'stock-vectors'
    if not tree.exists():
        shutil.copytree(root, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    additions = {
        'leaf_updates': 'pub(crate) fn stock_instrument(s:&str)->Result<String,String>{instrument(s)}',
        'visit_writes': 'pub(crate) fn stock_autofill(s:&str, sense:bool)->bool{autofill(s,sense)}',
        'lib': 'mod derives_oracle {\n'+Path('oracle/stock_vectors.rs').read_text()+'\n}',
    }
    for name, tests in additions.items():
        path = Path('web/src')/(name+'.rs')
        # Preserve the entire original source as a byte-identical prefix.
        (tree/path).write_bytes((root/path).read_bytes()+b'\n#[cfg(test)]\n'+tests.encode()+b'\n')
    inputs, expected = [], []
    counts = Counter()
    for line in Path('oracle/vectors.tsv').read_text().splitlines():
        fields = line.split('\t')
        kind = fields[0]
        if kind == 'runtime' or (kind == 'field' and fields[1] == '1'):
            end = -1
        elif kind == 'leaf' and fields[1] != '3':
            end = -2
        else:
            continue
        counts[kind] += 1
        inputs.append('\t'.join(fields[:end]))
        expected.append('\t'.join(fields[end:]))
    src, dst = work/'stock-input.tsv', work/'stock-output.tsv'
    src.write_text('\n'.join(inputs)+'\n')
    dst.unlink(missing_ok=True)
    cmd = ['cargo','test','--offline','--locked','-p','exact-static-web','--lib',
           '--','--exact','derives_oracle::stock_vector_answers']
    env = dict(suite.env, DERIVES_INPUT=str(src), DERIVES_OUTPUT=str(dst),
               CARGO_TARGET_DIR=str(Path(suite.env['CARGO_TARGET_DIR'])/'control'))
    result = subprocess.run(cmd, cwd=tree, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    (work/'stock-vectors.log').write_text(result.stdout)
    if result.returncode or not dst.exists():
        raise RuntimeError(result.stdout[-2000:])
    assert dst.read_text() == '\n'.join(expected)+'\n'
    info = dict(command=' '.join(cmd), matched=counts, total=len(inputs))
    (work/'stock-vectors.json').write_text(json.dumps(info, indent=2)+'\n')
    return info


if __name__ == '__main__':
    print(collect())
