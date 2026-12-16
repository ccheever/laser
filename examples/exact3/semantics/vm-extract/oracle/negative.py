"""Reject wrong K results and correct results returned without calling K."""
import csv
import os
from pathlib import Path
import re
import subprocess

from mutate import portable_binary
from sweep import PORTABLE, identity, prior


def mutations(work, portable, run):
    inputs = identity(PORTABLE + ['oracle/seeds.tsv', 'oracle/negative.py', 'oracle/check.py'])
    seeds = list(csv.DictReader(Path('oracle/seeds.tsv').read_text().splitlines(), delimiter='\t'))
    old = prior()
    if (old.get('k_seed_inputs') == inputs and
            old.get('k_seeds_refused') == [s['behavior'] for s in seeds]):
        print('Verified directed seed inputs', flush=True)
        return inputs, old['k_seeds_refused']
    # Require the same compiled driver to succeed before seeding any fault.
    root = work/'direct'
    root.mkdir()
    run(portable_binary(root, portable, run))
    refused = []
    for seed in seeds:
        before, after = seed['was'], seed['became']
        after = after.replace('\\n', '\n').replace('\\t', '\t')
        assert before in portable and before != after
        binary = portable_binary(root, portable.replace(before, after), run)
        check = subprocess.run([binary], timeout=60)
        assert check.returncode == 1, (seed['behavior'], check.returncode)
        refused.append(seed['behavior'])
    return inputs, refused


def bypass(root, work, reference, trace, run, original, normalize):
    # Only the negative builds have access to the Rust implementations.
    # Each build replaces one entry with its stock answer. Output must
    # still match and *only* the independent packet comparison must fail.
    module = root/'src/machine.rs'
    src = module.read_text()
    public = src[src.index('impl<V, E> Machine'):]
    entries = list(re.finditer(r'(?m)^\s*(?:pub fn (\w+)|fn (default)\b)[^{]*\{', public))
    functions = original[original.index('pub fn equal<'):original.index('/// Everything a body')]
    functions += original[original.index('fn pop<V>'):]
    stock = '\n#[allow(dead_code)] mod stock { use super::*;\n'+functions+'\n}\n'
    zero = original.split('pub fn new() -> Self {', 1)[1].split('\n    }', 1)[0]
    answers = {'new': zero, 'default': zero, 'equal': 'stock::equal(a,b)',
               'equal_items': 'stock::equal_items(xs,ys)', 'exec': 'stock::exec(host,m,ins)',
               'step': 'stock::step(host,m)', 'run': 'stock::run(host,m)'}
    assert {m[1] or m[2] for m in entries} == answers.keys()
    exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/adapter'
    refused = []
    try:
        for entry in entries:
            name = entry[1] or entry[2]
            off = len(src)-len(public)+entry.end()
            end = src.index('\n    }' if name in ('new', 'default') else '\n}', off)
            module.write_text(src[:off]+answers[name]+src[end:]+stock)
            run('cargo', 'build', '--offline', '--locked', '--release', '--manifest-path',
                root/'Cargo.toml', '--example', 'adapter')
            path = work/(name+'.bin')
            output = run(exe, env=dict(os.environ, VM_TRACE=str(path)))
            assert normalize(output) == reference, name
            assert path.read_bytes() != trace, name
            refused.append(name)
    finally:
        module.write_text(src)
    return refused
