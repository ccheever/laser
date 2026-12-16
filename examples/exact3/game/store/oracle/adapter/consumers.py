"""Check the emitted Rust consumers as well as the generated FFI call traces."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys


def digest(source):
    return hashlib.sha256(source).hexdigest()


def sources(lane):
    src = lane/'scratch/store-overlay/game/store/src'
    stock = lane/'rust/game/store/src'
    for path in sorted(src.rglob('*.rs')):
        name = path.relative_to(src).as_posix()
        original = (stock/name).read_bytes()
        adapted = path.read_bytes()
        if adapted != original:
            yield name, original, adapted


def check(lane, entries):
    # A caller can compute the same result locally after a successful FFI
    # call. A trace, an unwrap and output equality cannot detect that edit.
    # Verify both sides of the reviewed transformation, including all code
    # after the call. Hash the emitted Rust, not its Python generator.
    with Path('oracle/adapter/consumers.tsv').open() as stream:
        reviewed = {row['source']: row for row in csv.DictReader(stream, delimiter='\t')}
    calls = {}
    for name, original, adapted in sources(lane):
        pair = reviewed.pop(name)
        assert digest(original) == pair['stock'], name
        assert digest(adapted) == pair['forwarding'], f'Review emitted Rust changes in {name}'
        for fn in re.findall(rb'\b(gs_\w+)\s*\(', adapted):
            candidates = [key for key in entries if key.split('.')[1] == fn.decode()]
            if fn == b'gs_release':
                owner = {'holds.rs':'holds', 'page.rs':'slab'}[name]
                candidates = [key for key in candidates if key.startswith(owner+'.')]
            assert len(candidates) == 1, (fn, candidates)
            calls.setdefault(candidates[0], []).append(name)
    assert not reviewed, ('restored original Rust sources', sorted(reviewed))
    assert calls and set(calls) == set(entries), set(calls)^set(entries)
    print(f"Verified {len(calls)} linked bindings at {sum(map(len,calls.values()))} Rust call sites")


if __name__ == '__main__':
    root = Path(os.environ['LANE_ROOT'])
    if sys.argv[1:] == ['--show']:
        print('source\tstock\tforwarding')
        for name, original, adapted in sources(root):
            print(name, digest(original), digest(adapted), sep='\t')
    else:
        assert not sys.argv[1:]
        data = json.loads(Path('evidence.json').read_text())
        assert not data['failures']
        check(root, data['rung3']['bypass']['rejected'])
